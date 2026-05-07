# AutoPlayKit 模块地图

## 目的
定义 AutoPlayKit 的长期模块分布、模块职责、非职责和阶段归属，避免后续实现时边界混乱。

## 背景
需求阶段已经识别出多个关键能力：窗口上下文、坐标系统、感知、识别、场景图、导航、动作执行、任务执行、Overlay、Interruption、Recovery、Trace、Adapter 和工具链。模块地图用于将这些能力组织成稳定结构。

## 模块总览
```text
Application Layer
  CLI / Examples / Future GUI

Adapter Layer
  GameAdapter / AdapterRegistry / DomainData

Runtime Layer
  RuntimeContext / RuntimeLoop / StopController / Scheduler

Scene Layer
  Scene / Overlay / Interruption / SceneGraph / SceneResolver

Execution Layer
  Navigator / TaskRunner / RecoveryManager

Provider Layer
  WindowProvider / PerceptionProvider / ActionExecutor / OcrProvider

Foundation Layer
  CoordinateSystem / Trace / ErrorModel / Config
```

## Application Layer
职责：
- 提供 SDK 使用入口。
- 承载 CLI、示例程序和未来 GUI。
- 组装 Runtime、Provider 和 Game Adapter。

不负责：
- 不包含核心识别和执行逻辑。
- 不直接写游戏业务逻辑。

阶段：
- Phase 1：示例 CLI 或最小入口。
- Phase 4：Authoring Tools 和未来 GUI。

## Adapter Layer
职责：
- 注册具体游戏能力。
- 提供 Scene、Transition、Detector、TaskHandler。
- 提供 Overlay、Interruption、BlockedReason 处理策略。
- 加载或声明领域数据。

不负责：
- 不管理底层窗口和输入。
- 不实现通用路径规划。
- 不实现通用 Trace。

阶段：
- Phase 1：一个塔防入口 Adapter 原型。
- Phase 3：领域数据和策略系统。

## Runtime Layer
职责：
- 维护运行时上下文。
- 驱动主循环。
- 协调窗口、感知、识别、导航、任务和 Trace。
- 管理停止、暂停、超时和生命周期。

不负责：
- 不知道具体游戏业务含义。
- 不直接执行平台输入。

阶段：
- Phase 1：最小 RuntimeContext 和运行入口。
- Phase 2：StopController、超时、暂停增强。
- Phase 5：调度和多 Adapter 编排增强。

## Scene Layer
职责：
- 建模 BaseScene、Overlay、Interruption。
- 管理 SceneGraph。
- 根据 Detector 结果解析当前状态。
- 提供场景候选、置信度和识别证据。

不负责：
- 不直接点击或按键。
- 不执行任务策略。

阶段：
- Phase 1：BaseScene、Anchor、Transition、SceneGraph。
- Phase 2：Overlay 和 Loading。
- Phase 3：Dialogue、Choice、WaitState 等复杂 Interruption。

## Execution Layer
职责：
- `Navigator` 根据 SceneGraph 规划路径并执行跳转。
- `TaskRunner` 管理任务处理器生命周期。
- `RecoveryManager` 协调失败恢复。

不负责：
- 不做底层截图。
- 不包含具体 Detector 算法。

阶段：
- Phase 1：BFS Navigator、TaskHandler 接管、基础失败返回。
- Phase 2：分层 retry、fallback、precondition、success condition。

## Provider Layer
职责：
- 封装平台能力。
- `WindowProvider` 管理目标窗口。
- `PerceptionProvider` 截图或获取画面。
- `ActionExecutor` 执行键鼠等动作。
- `OcrProvider` 提供 OCR 能力。

不负责：
- 不知道 SceneGraph。
- 不决定任务策略。

阶段：
- Phase 1：Windows 基础 Provider。
- Phase 5：ADB、硬件输入、模拟器等更多 Provider。

## Foundation Layer
职责：
- 坐标系统。
- 错误模型。
- Trace 事件和存储。
- 配置和基础类型。

不负责：
- 不包含业务流程。

阶段：
- Phase 1：CoordinateSpace、TraceWriter、基础错误模型。
- Phase 2-4：Replay、Trace Schema、配置 DSL。

## 关键模块依赖
推荐依赖方向：

```text
Application -> Runtime -> Execution -> Scene -> Provider/Foundation
Adapter ----^          -> Scene/Foundation
```

约束：
- Provider 不依赖 Adapter。
- Foundation 不依赖上层模块。
- Core Runtime 不依赖具体游戏业务。
- Adapter 可以依赖 SDK 类型，但不能修改 SDK 核心行为。

## 当前阶段
Phase 0：模块地图初版。

## 待确认问题
- Runtime 和 Scene 是否拆成独立包。
- Provider 是否在 Phase 1 就做 trait/interface 插拔。
- Scheduler 是否 Phase 1 完全不做，还是只预留接口。

## 关联文档
- [总体架构](overview.md)
- [运行时流程](runtime_flow.md)
- [详细设计目录](../03_detailed_design/README.md)
