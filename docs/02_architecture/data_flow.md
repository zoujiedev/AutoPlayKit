# AutoPlayKit 数据流

## 目的
定义 AutoPlayKit 中关键数据如何在 Window、Perception、Recognition、Scene、Navigation、Task、Recovery 和 Trace 之间流动。

## 背景
自动化 SDK 的稳定性依赖清晰的数据边界。截图、识别证据、坐标转换、动作、验证结果和错误必须被结构化传递，不能依赖隐式全局状态或裸坐标。

## 核心数据对象
```text
WindowContext
CoordinateSpec
PerceptionSnapshot
DetectionResult
RecognitionResult
RuntimeState
SceneGraph
TransitionPlan
ActionCommand
ActionResult
VerificationResult
RecoveryResult
TaskResult
TraceEvent
```

## 数据流总览
```text
WindowProvider
  -> WindowContext

PerceptionProvider(WindowContext, Region)
  -> PerceptionSnapshot

Detector(PerceptionSnapshot, Anchor)
  -> DetectionResult

SceneResolver(DetectionResult[])
  -> RuntimeState

Navigator(RuntimeState, SceneGraph, Target)
  -> TransitionPlan

ActionExecutor(ActionCommand, CoordinateTransformer)
  -> ActionResult

Verifier(PerceptionSnapshot, ExpectedState)
  -> VerificationResult

RecoveryManager(Error, RuntimeState)
  -> RecoveryResult

TraceWriter(...)
  -> TraceEvent
```

## WindowContext 数据
来源：
- `WindowProvider`。

包含：
- 窗口标识。
- 窗口矩形。
- 客户区矩形。
- DPI scale。
- 显示器信息。
- 前台/最小化状态。
- 窗口模式推断。

使用者：
- `PerceptionProvider` 用于截图。
- `CoordinateTransformer` 用于坐标转换。
- `SafetyCheck` 用于焦点和窗口状态判断。
- `TraceWriter` 用于记录上下文。

## CoordinateSpec 数据
所有区域和点位都必须带坐标空间：

```text
CoordinateSpec {
  space: Screen | Window | Client | Normalized | Game | Grid
  point | rect
  layoutProfile?
}
```

流向：
- Adapter 定义 Anchor 和 Action 时产生。
- CoordinateTransformer 将其转换到目标 Provider 所需坐标。
- Trace 记录原始坐标和转换后坐标。

## PerceptionSnapshot 数据
来源：
- `PerceptionProvider`。

包含：
- 截图引用。
- 截图尺寸。
- 捕获区域。
- 坐标空间。
- 关联 WindowContext。
- 时间戳。

使用者：
- Detector。
- Trace。
- Replay。

## DetectionResult 数据
来源：
- Detector。

包含：
- detector id。
- matched。
- confidence。
- evidence。
- matched region。
- source type：ocr、template、color、custom。
- raw output。

使用者：
- SceneResolver。
- OverlayResolver。
- Trace。

## RuntimeState 数据
来源：
- SceneResolver。

包含：
- 当前 BaseScene 候选。
- Overlay 列表。
- Interruption。
- BlockedReason。
- SystemState。
- 置信度和冲突信息。

使用者：
- Navigator。
- TaskRunner。
- RecoveryManager。
- Trace。

## TransitionPlan 数据
来源：
- Navigator。

包含：
- 起点 Scene。
- 目标 Scene。
- Transition 列表。
- 每一步 Action。
- 每一步 expected state。
- cost 或 priority。

Phase 1：
- BFS 路径。
- 不做条件边和权重边。

后续：
- 条件边。
- 动态边。
- 权重路径。
- Recovery 边。

## ActionCommand 数据
来源：
- Transition 或 TaskHandler。

包含：
- action type。
- 坐标或按键。
- 坐标空间。
- preDelay。
- postDelay。
- verify policy。
- retry policy。

使用者：
- ActionExecutor。
- TraceWriter。

## VerificationResult 数据
来源：
- Verifier 或 Navigator。

包含：
- expected。
- actual。
- success。
- evidence。
- elapsed。
- error。

使用者：
- Navigator。
- TaskRunner。
- RecoveryManager。
- TraceWriter。

## TraceEvent 数据
TraceEvent 是所有关键数据的事实记录，不应该只记录日志文本。

事件类型：
- runtime_started。
- window_resolved。
- snapshot_captured。
- detection_completed。
- state_resolved。
- action_started。
- action_completed。
- verification_completed。
- recovery_started。
- recovery_completed。
- task_started。
- task_completed。
- runtime_failed。

Phase 1 存储建议：
```text
trace/
  run-<timestamp>/
    events.jsonl
    screenshots/
      000001.png
      000002.png
```

## Replay 数据要求
为了后续 Replay，Phase 1 Trace 至少要保留：
- 截图文件。
- 截图与事件的关联 id。
- Detector 输入区域。
- Detector 输出。
- SceneResolver 决策。

## 当前阶段
Phase 0：数据流设计初版。

## 待确认问题
- Phase 1 Trace 是否采用 JSONL + 图片目录。
- 是否在 Phase 1 记录 raw OCR output。
- 坐标转换过程是否每次都写入 Trace。

## 关联文档
- [总体架构](overview.md)
- [运行时流程](runtime_flow.md)
- [ADR-0004 坐标空间强制声明](../07_decisions/ADR-0004-coordinate-space-required.md)
