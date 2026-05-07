# AutoPlayKit 需求澄清

## 目的
沉淀当前已讨论的全部需求、设想、边界和阶段归属，为后续架构设计、详细设计和开发计划提供依据。

## 背景
项目目标是设计一套通用游戏自动化 SDK。参考项目 NZM_CMD 和 MINKE 证明了“场景导航 + 业务接管”和“执行端 + 数据生产端分离”的价值，但 AutoPlayKit 不直接重构或迁移这些项目，而是吸收其设计经验。

## 总体需求
- AutoPlayKit 应是通用游戏自动化 SDK，而不是单游戏脚本。
- SDK 核心应和游戏业务逻辑分离。
- 每个游戏通过 Game Adapter 接入。
- 第一阶段优先 Windows PC。
- 第一阶段优先代码 SDK。
- 第一验证领域为塔防流程。
- 设计应符合标准软件工程流程，先文档、后开发。

## 核心执行闭环
AutoPlayKit 的运行时闭环为：
```text
Perception -> Recognition -> Scene State -> Planning -> Action -> Verification -> Recovery -> Trace
```

能力要求：
- 感知当前窗口或画面。
- 识别当前 BaseScene、Overlay 和 Interruption。
- 基于 SceneGraph 判断可执行动作和可达目标。
- 通过 Navigator 规划路径。
- 通过 ActionExecutor 执行动作。
- 每一步后验证结果。
- 失败时进入 Recovery。
- 全过程写入 Trace。

## 分辨率与窗口兼容需求
AutoPlayKit 不应要求用户固定桌面分辨率或游戏分辨率为 1920x1080。

必须设计：
- `WindowContext`：目标窗口、客户区、DPI、显示器、窗口模式。
- `CoordinateSpace`：屏幕坐标、窗口坐标、客户区坐标、归一化坐标、游戏坐标、网格坐标。
- `CoordinateTransformer`：不同坐标空间之间转换。
- `LayoutProfile`：Adapter 声明设计基准和缩放策略。
- `CalibrationAnchor`：通过稳定锚点校准 UI 偏移和缩放。

原则：
- 核心 API 不允许裸坐标。
- 所有识别区域和动作坐标必须声明坐标空间。
- Action 执行前必须转换到实际屏幕坐标。
- Perception 应优先支持窗口/客户区截图，而不是默认全屏截图。

阶段归属：
- Phase 1：坐标空间类型和基础窗口截图。
- Phase 2：窗口焦点和失焦保护。
- Phase 3：完整布局校准和多分辨率适配。
- Phase 5：多显示器、高 DPI 混合环境和更多输入后端。

## 场景建模需求
需要区分以下状态类型：
- `BaseScene`：主流程界面，如大厅、玩法选择、战斗中、结算页。
- `Overlay`：叠加弹窗，如奖励、确认框、活动广告、网络提示。
- `Interruption`：流程打断但不一定是错误，如加载、剧情、对话、匹配等待。
- `Recovery`：偏离预期或失败后的纠正流程。
- `BlockedReason`：业务条件不满足，如体力不足、次数用完、背包满。
- `SystemState`：窗口失焦、目标窗口消失、系统弹窗、游戏崩溃。
- `SessionState`：登录、服务器选择、角色选择、断线重连。
- `SpatialState`：地图、镜头、角色位置、朝向、遮挡。

## Interruption 需求
需要支持：
- 加载动画：只能等待，需有超时。
- 可跳过剧情：检测跳过入口，执行跳过和确认。
- 不可跳过剧情：合法等待，避免误判卡死。
- 线性对话：点击继续直到消失。
- 分支对话：由 Adapter 或 Task 指定选择 A/B/C。
- 新手引导：后期支持按引导高亮执行动作。
- 匹配等待：等待队友、倒计时、匹配失败重试。

第一阶段只需预留概念，优先实现简单 Loading/Overlay。

## Recovery 需求
Recovery 应分层：
- Action-level retry：单个动作失败重试。
- Transition-level retry：点击后未进入预期界面。
- Scene-level recovery：当前界面识别失败或进入未知界面。
- Task-level fallback：任务内部失败后的降级处理。
- Global recovery：窗口失焦、断线、长时间卡住等全局恢复。

Recovery 不能替代 Interruption。Interruption 是预期内打断，Recovery 是偏离预期后的纠正。

## Trace 与 Replay 需求
Trace 是核心能力，不是后期附属功能。

Trace 至少记录：
- 时间戳。
- 当前窗口信息。
- 截图或截图引用。
- 识别候选 Scene。
- 命中的 Anchor 和置信度。
- 执行的 Action。
- 预期目标。
- 实际结果。
- 耗时。
- 错误和恢复过程。

Replay 后期应支持：
- 不打开游戏，用历史截图调试 Detector。
- 重放导航判断。
- 对比新旧识别器结果。

阶段归属：
- Phase 1：Trace 日志和截图保存。
- Phase 2：离线 Detector Replay 初版。
- Phase 4：可视化 Trace 查看工具。

## Game Adapter 需求
SDK 核心负责：
- 窗口与截图。
- 坐标转换。
- Detector 接口。
- SceneGraph。
- Navigator。
- ActionExecutor。
- TaskRunner。
- Recovery。
- Trace。

Game Adapter 负责：
- 具体游戏 Scene。
- 具体 Anchor 和 Detector 配置。
- 具体 Transition。
- 具体 TaskHandler。
- 具体业务数据，如塔防地图、波次、策略。
- 具体 Overlay 和 Interruption 处理策略。

## 安全和合规边界
AutoPlayKit 面向学习、测试和个人自动化研究。

明确不提供：
- 绕过反作弊。
- 隐藏输入。
- 进程注入。
- 内存篡改。
- 网络协议伪造。
- 破坏游戏公平性的能力。

第一阶段优先使用普通截图和普通输入。

## 非功能需求
- 可维护：模块职责明确，文档先行。
- 可调试：每一步可观测。
- 可扩展：Perception、Action、Adapter 可插拔。
- 可测试：核心规划逻辑可脱离真实游戏测试。
- 可恢复：失败路径有明确错误模型。
- 可迁移：不强绑定固定分辨率和绝对屏幕坐标。

## 当前阶段
Phase 0：需求澄清和设计文档阶段。

## 待确认问题
- 首选实现语言。
- 第一阶段真实截图识别方式。
- 第一阶段 ActionExecutor 是否只做软件键鼠。
- 是否需要在 Phase 1 支持独占全屏，或先支持窗口/无边框。

## 关联文档
- [产品愿景](vision.md)
- [阶段范围](scope.md)
- [阶段计划](../06_project_plan/phase_plan.md)
- [运行场景矩阵](../05_testing/scenario_matrix.md)
