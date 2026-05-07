# AutoPlayKit 阶段计划

## 目的
将长期蓝图拆分为可执行阶段，明确每个阶段的目标、交付物、非目标和验收标准。

## Phase 0：设计阶段
目标：
- 完成需求澄清和标准化文档体系。

交付物：
- 产品愿景。
- 需求澄清。
- 阶段范围。
- 术语表。
- 参考项目分析。
- 阶段计划。
- 开放问题。
- ADR。
- 非功能需求。
- 需求追踪矩阵。
- 设计评审清单。
- 开发就绪检查。
- 文档完整性审查。

验收标准：
- 后续开发者能理解项目目标、边界和第一阶段范围。
- 长期能力和当前能力有明确阶段标注。
- 关键设计原则有文档记录。
- Phase 1 实现方案可直接用于初始化代码骨架。

## Phase 1：最小可运行 SDK
目标：
- 验证场景导航、任务接管和 Trace 闭环。

交付物：
- 基础 Core Runtime。
- Windows 窗口截图。
- 基础 ActionExecutor。
- Detector 接口和至少两种基础 Detector。
- SceneGraph 和 BFS Navigator。
- TaskHandler 接管机制。
- Trace 日志。
- 塔防入口或准备界面 Adapter 原型。

非目标：
- 不做普通用户 GUI。
- 不做完整自动打一局。
- 不做复杂 3D 导航。
- 不做多平台。
- 不做配置 DSL。

验收标准：
- 可以识别当前界面。
- 可以从当前界面导航到目标 Scene。
- 到达 handler Scene 后可以移交任务处理器。
- 失败时能留下截图、识别证据、动作和错误原因。

## Phase 2：任务执行与恢复增强
目标：
- 让任务执行具备基本稳定性。

交付物：
- Task 状态机。
- Loading 和 SimpleOverlay。
- Action/Transition/Task 重试。
- precondition、success condition、timeout、fallback。
- Detector Replay 初版。

验收标准：
- 能处理简单弹窗和加载。
- 能区分任务失败、业务阻塞和系统错误。
- 能用历史截图重放识别逻辑。

## Phase 3：领域数据与策略系统
目标：
- 支持更复杂的塔防策略和领域数据。

交付物：
- Adapter domain data 加载机制。
- 地图/策略 schema 初版。
- 完整坐标系统和布局校准。
- 塔防波次、阶段和策略执行原型。

验收标准：
- 策略数据不硬编码在 SDK 核心。
- 不同分辨率和窗口大小下能通过坐标转换执行基础动作。

## Phase 4：工具链与配置化
目标：
- 降低 Adapter 编写和调试成本。

交付物：
- 截图标注工具。
- OCR/模板测试工具。
- Trace 查看工具。
- 配置 DSL 初版。
- SceneGraph 配置导出。

验收标准：
- 开发者可以用工具采集识别区域和模板。
- 可从稳定代码 API 映射到配置 DSL。

## Phase 5：扩展生态
目标：
- 扩展更多游戏、平台和执行后端。

交付物：
- 多 Adapter 管理。
- 多输入输出后端。
- ADB/模拟器支持。
- 高级 Planner。
- 更完整 Replay 和报告。

验收标准：
- SDK 核心无需修改即可接入新 Adapter 和新后端。

## 当前阶段
Phase 0 文档完成，准备进入 Phase 1。

## 关联文档
- [路线图](../00_product/roadmap.md)
- [范围](../00_product/scope.md)
- [Phase 1 实现方案](phase1_implementation_plan.md)
- [技术选型汇总](technology_selection.md)
- [需求追踪矩阵](requirements_traceability.md)
- [开发就绪检查](implementation_readiness.md)
- [文档完整性审查](documentation_audit.md)
- [开放问题](open_questions.md)
