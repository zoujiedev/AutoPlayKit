# 错误模型

## 目的
定义 AutoPlayKit 的错误分类、错误结构和模块错误边界，确保失败原因可判断、可恢复、可写入 Trace。

## 背景
游戏自动化失败原因复杂，包括窗口失焦、截图失败、识别失败、路径不存在、点击无效、任务条件不满足等。错误模型必须区分系统错误、识别错误、导航错误、任务错误和业务阻塞。

## 错误结构
```text
AutoPlayKitError {
  code: string
  category: ErrorCategory
  message: string
  details?: object
  cause?: AutoPlayKitError
  recoverable: boolean
  traceEventId?: string
}
```

## ErrorCategory
```text
SystemError
WindowError
PerceptionError
RecognitionError
SceneError
NavigationError
ActionError
TaskError
BlockedError
RecoveryError
TraceError
AdapterError
InterruptedError
ConfigurationError
```

## WindowError
```text
WindowNotFound
WindowAmbiguous
WindowMinimized
WindowNotForeground
ClientRectUnavailable
UnsupportedWindowMode
```

## PerceptionError
```text
CaptureFailed
RegionOutOfBounds
UnsupportedCaptureMode
ImageDecodeFailed
ImageSaveFailed
```

## RecognitionError / SceneError
```text
DetectorFailed
SceneNotDetected
SceneConflict
LowConfidence
UnknownScene
OverlayUnhandled
InterruptionUnhandled
```

## NavigationError
```text
StartSceneUnknown
TargetSceneMissing
PathNotFound
TransitionActionFailed
TransitionVerifyFailed
MaxStepsExceeded
NavigationTimeout
```

## ActionError
```text
UnsupportedAction
CoordinateConversionFailed
TargetOutOfBounds
InputBackendFailed
ActionTimeout
Stopped
```

## TaskError / BlockedError
```text
HandlerNotFound
PreconditionFailed
TaskStepFailed
TaskTimeout
TaskCancelled
TaskVerificationFailed

InsufficientResource
DailyLimitReached
InventoryFull
LevelTooLow
ActivityClosed
```

## RecoveryError
```text
RecoveryNotAvailable
RecoveryAttemptFailed
RecoveryMaxAttemptsExceeded
RecoveryTimeout
RecoveryMadeNoProgress
```

## AdapterError
```text
AdapterInvalid
SceneDuplicate
TransitionTargetMissing
HandlerMissing
LayoutProfileMissing
DomainDataLoadFailed
UnsupportedSdkVersion
```

## 可恢复性
`recoverable` 表示 SDK 是否可以尝试恢复。

示例：
- WindowNotForeground：Phase 1 不自动恢复，可标记 false 或 user-action。
- TransitionVerifyFailed：Phase 2 可恢复。
- ActivityClosed：业务阻塞，不应恢复为成功。

## Trace 要求
错误事件必须记录：
- code。
- category。
- message。
- details。
- recoverable。
- 关联截图。
- cause 链。

## 当前阶段
Phase 0：错误模型草案。

## 待确认问题
- recoverable 是否使用 boolean 还是 enum。
- Phase 1 是否只实现最小错误集合。
- 业务阻塞是否独立于 Error，作为 TaskResult.status。

## 关联文档
- [运行时流程](../02_architecture/runtime_flow.md)
- [Trace Schema](trace_schema.md)
