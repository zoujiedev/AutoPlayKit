# Recovery 详细设计

## 目的
定义 AutoPlayKit 如何处理执行偏离预期、识别失败、跳转失败、任务失败、窗口异常等情况，并与 Interruption、Overlay、Trace 区分清楚。

## 背景
自动化系统不可能假设每一步都成功。Recovery 的目标不是掩盖错误，而是在可控范围内尝试纠正，并在无法恢复时给出结构化失败原因和完整 Trace。

## 职责
Recovery 模块负责：
- 接收错误和 RuntimeState。
- 根据错误层级选择恢复策略。
- 执行恢复动作。
- 限制重试次数和恢复时间。
- 记录恢复过程。
- 返回 RecoveryResult。

## 不负责
Recovery 不负责：
- 不处理预期内打断。Loading、剧情、对话属于 Interruption。
- 不处理普通 Overlay 的正常关闭。
- 不包含具体游戏业务策略。
- 不绕过安全检查。
- 不无限重试。

## 恢复层级
```text
Action-level retry
Transition-level retry
Scene-level recovery
Task-level fallback
Global recovery
```

## Action-level retry
适用：
- 单次点击或按键执行失败。
- 输入后端短暂失败。

限制：
- 仅重试同一 Action。
- 不改变导航状态。

## Transition-level retry
适用：
- 点击后未到达预期 Scene。
- UI 动画或输入被吞。

策略：
- 重新识别当前状态。
- 若仍在原 Scene，可重试 Transition。
- 若进入其他 Scene，转 Scene-level recovery。

## Scene-level recovery
适用：
- 当前 Scene 识别失败。
- 进入未知界面。
- Scene 冲突。

策略：
- 重新截图识别。
- 处理可识别 Overlay/Interruption。
- 调用 Adapter 提供的 scene recovery action，如返回主页。

## Task-level fallback
适用：
- TaskHandler 内部步骤失败。
- 业务步骤无法继续。

策略：
- 调用 TaskHandler fallback。
- 返回 blocked、failed 或重试。

## Global recovery
适用：
- 窗口失焦。
- 目标窗口消失。
- 游戏崩溃。
- 长时间无进展。
- 用户停止。

策略：
- Phase 1 默认停止并返回错误。
- 后续可支持重新激活窗口、等待重连、回到主页。

## RecoveryStrategy
```text
RecoveryStrategy {
  id: string
  scope: action | transition | scene | task | global
  match(error, state) -> boolean
  recover(context, error, state) -> RecoveryResult
}
```

Phase 1：
- 内置最小策略：失败返回、写 Trace。

Phase 2：
- Transition retry。
- Scene re-detect。
- Adapter recovery action。

## RecoveryResult
```text
RecoveryResult {
  status: recovered | failed | skipped | stopped
  attempts: number
  newState?: RuntimeState
  error?: Error
}
```

## 与 Interruption 的区别
Interruption：
- 是预期内流程打断。
- 如 Loading、剧情、对话、匹配。
- 由 InterruptionHandler 处理。

Recovery：
- 是偏离预期或失败后的纠正。
- 如跳转失败、识别失败、未知界面。

原则：
- 不要把所有异常都塞进 Recovery。

## 与 Adapter 的关系
SDK 提供恢复框架。

Adapter 可以提供：
- 关闭特定弹窗。
- 返回主页动作。
- 从未知界面恢复到大厅。
- 任务 fallback。

SDK 不应写死 ESC/Space 等游戏相关恢复动作。

## 错误处理
```text
RecoveryNotAvailable
RecoveryAttemptFailed
RecoveryMaxAttemptsExceeded
RecoveryTimeout
RecoveryMadeNoProgress
```

## Trace 要求
记录：
- recovery_started。
- error input。
- selected strategy。
- attempt count。
- recovery action。
- new RuntimeState。
- recovery result。

## 边界情况
- 恢复动作导致更坏状态。
- 连续 Overlay 打断恢复。
- 识别失败但实际任务已完成。
- 回主页会丢失任务进度。
- 重试动作有副作用。
- 用户手动接管后状态改变。

## Phase 1 设计取舍
应实现：
- RecoveryResult。
- 基础错误出口。
- Trace 记录失败。
- 不无限重试。

暂不实现：
- 自动回主页。
- 复杂恢复策略注册。
- 任务 checkpoint。
- 人工接管继续。

## 测试点
- Transition 失败后返回结构化错误。
- 无恢复策略时写 Trace。
- 最大重试次数限制生效。
- Recovery 不处理 Loading。
- Adapter recovery action 可被调用。

## 当前阶段
Phase 0：详细设计初版。

## 待确认问题
- Phase 1 是否实现 Transition retry。
- 是否需要全局停止热键进入 Recovery 设计。
- Adapter recovery action 的 API 形态。

## 关联文档
- [Interruption 与 Overlay 设计](interruption_overlay.md)
- [Navigator 设计](navigator.md)
- [Trace/Replay 设计](trace_replay.md)
