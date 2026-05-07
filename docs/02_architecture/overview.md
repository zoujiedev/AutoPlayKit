# AutoPlayKit 总体架构

## 目的
定义 AutoPlayKit 的系统分层、核心运行闭环、模块协作方式和长期架构边界，为后续详细设计和 Phase 1 实现方案提供依据。

## 背景
AutoPlayKit 的目标是构建通用游戏自动化 SDK，而不是单游戏脚本。需求阶段已经明确：Windows PC 优先、代码 SDK 优先、塔防流程作为首个验证领域、所有坐标必须声明坐标空间、Trace 是核心能力。总体架构需要保证第一阶段可落地，同时不堵死后续 Overlay、Interruption、Replay、配置化和多后端扩展。

## 架构定位
AutoPlayKit 由四类能力组成：

```text
Core Runtime
  通用执行运行时

Providers
  可替换的系统能力提供者，如截图、OCR、输入、窗口管理

Game Adapter
  具体游戏适配层，提供 Scene、Detector、Transition、TaskHandler、业务数据

Authoring Tools
  后期工具链，如截图标注、模板测试、Trace 查看、配置导出
```

Phase 1 重点实现 `Core Runtime + 基础 Providers + 一个 Game Adapter 原型`。Authoring Tools 后置。

## 总体分层
```text
+-------------------------------------------------------------+
|                         Application                         |
|                  CLI / Example / Future GUI                 |
+-------------------------------------------------------------+
|                         Game Adapter                        |
|       Scenes / Transitions / Tasks / Overlays / Data        |
+-------------------------------------------------------------+
|                         Core Runtime                        |
| RuntimeContext / Navigator / TaskRunner / Recovery / Trace  |
+-------------------------------------------------------------+
|                    Recognition & Scene System               |
| Detector / Anchor / SceneResolver / OverlayResolver         |
+-------------------------------------------------------------+
|                         Providers                           |
| WindowProvider / PerceptionProvider / ActionExecutor / OCR  |
+-------------------------------------------------------------+
|                          Platform                           |
|             Windows Window / Screenshot / Keyboard / Mouse  |
+-------------------------------------------------------------+
```

## 核心闭环
运行时主闭环为：

```text
WindowContext
-> Perception Snapshot
-> Recognition
-> Scene Resolution
-> Interruption / Overlay Handling
-> Navigation or Task Execution
-> Verification
-> Recovery
-> Trace
```

解释：
- `WindowContext` 确认目标窗口、客户区、DPI、坐标基准和焦点状态。
- `Perception Snapshot` 捕获当前窗口或区域画面。
- `Recognition` 运行 Detector，生成识别证据和置信度。
- `Scene Resolution` 解析当前 BaseScene、Overlay 和 Interruption。
- `Interruption / Overlay Handling` 优先处理加载、剧情、弹窗等打断。
- `Navigation or Task Execution` 根据目标执行导航或任务处理器。
- `Verification` 校验动作是否达到预期。
- `Recovery` 处理偏离预期和失败。
- `Trace` 记录每一步事实。

## 核心职责边界
SDK 核心负责：
- 运行时上下文和生命周期。
- 窗口上下文和坐标转换。
- Provider 抽象。
- Detector 运行和 Scene 解析。
- SceneGraph 路径规划。
- Action 执行调度。
- TaskHandler 生命周期。
- Recovery 协调。
- Trace 记录。

Game Adapter 负责：
- 具体游戏 Scene 定义。
- 具体识别 Anchor 和 Detector 参数。
- 具体 Transition 和动作语义。
- 具体 TaskHandler。
- 具体 Overlay、Interruption、BlockedReason 判断。
- 具体领域数据，如塔防地图和策略。

Authoring Tools 负责：
- 辅助采集识别区域。
- 模板和 OCR 测试。
- Trace 可视化。
- 后期配置 DSL 导出。

## Phase 1 架构收敛
Phase 1 只实现最小闭环：

```text
RuntimeContext
WindowProvider
PerceptionProvider
CoordinateTransformer
Detector interface
SceneGraph
Navigator
ActionExecutor
TaskHandler interface
TraceWriter
Example GameAdapter
```

Phase 1 不实现：
- 完整 Overlay/Interruption 系统，只预留接口并实现最简单处理。
- 完整 Replay，只保证 Trace 数据足够后续重放。
- 配置 DSL。
- Authoring Tools。
- 多平台和多后端完整实现。

## 架构原则
- 坐标空间显式化：所有区域和动作坐标必须声明 `CoordinateSpace`。
- Game Adapter 隔离业务：SDK 核心不包含塔防波次、地图策略等业务逻辑。
- 可观测优先：每个关键判断和动作必须可进入 Trace。
- Provider 可替换：截图、OCR、输入、窗口管理不与核心逻辑硬耦合。
- 代码 SDK 优先：先用代码 API 打磨抽象，配置 DSL 后置。
- 前台安全优先：Phase 1 默认目标窗口必须在前台，失焦应暂停或失败。

## 当前阶段
Phase 0：架构设计初版。

## 待确认问题
- Phase 1 实现语言。
- Phase 1 Provider 技术选型。
- Phase 1 Detector 组合。
- Trace 存储格式是否采用 JSONL + 图片文件。

## 关联文档
- [需求澄清](../00_product/requirements.md)
- [模块地图](module_map.md)
- [运行时流程](runtime_flow.md)
- [扩展模型](extension_model.md)
- [阶段计划](../06_project_plan/phase_plan.md)
