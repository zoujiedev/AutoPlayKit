# Interruption 与 Overlay 详细设计

## 目的
定义 AutoPlayKit 如何处理加载、剧情、对话、匹配等待等流程打断，以及奖励、确认、广告、网络提示等弹窗。

## 背景
游戏流程中大量不稳定性来自“当前主界面之外”的状态。如果把加载、剧情、对话、弹窗都当成普通 Scene，会让导航图膨胀且恢复逻辑混乱。因此需要将 Overlay 和 Interruption 作为一等模型。

## 职责
本模块负责：
- 定义 Overlay 和 Interruption 类型。
- 规定识别优先级。
- 提供处理器模型。
- 在 Runtime 主循环中优先处理打断和弹窗。
- 将处理过程写入 Trace。

## 不负责
本模块不负责：
- 不定义所有具体游戏弹窗。
- 不替代 Recovery。
- 不决定业务选择 A/B。
- 不执行底层输入细节。

## Overlay
Overlay 是叠加在 BaseScene 上的 UI。

例子：
- 奖励弹窗。
- 确认框。
- 活动广告。
- 网络提示。
- 背包满提示。

数据结构：
```text
Overlay {
  id: string
  priority: number
  anchors: Anchor[]
  handler: OverlayHandler
  repeatPolicy?: untilGone | once | maxTimes
}
```

## Interruption
Interruption 是打断主流程的状态。

类型：
- `loading`
- `skippable_cutscene`
- `blocking_cutscene`
- `linear_dialogue`
- `choice_dialogue`
- `wait_state`
- `tutorial`
- `custom`

数据结构：
```text
Interruption {
  id: string
  type: InterruptionType
  priority: number
  anchors: Anchor[]
  handler: InterruptionHandler
  timeout?: Duration
}
```

## 处理优先级
```text
SystemState > Interruption > Overlay > BaseScene
```

Overlay 内部按 priority 从高到低处理。

建议优先级：
- 断线/重连：高。
- 确认框：中高。
- 奖励弹窗：中。
- 活动广告：低。

## Handler 模型
```text
OverlayHandler.handle(context, match) -> HandlerResult
InterruptionHandler.handle(context, match) -> HandlerResult

HandlerResult {
  status: handled | stillActive | skipped | blocked | failed
  actionTaken?: ActionCommand
  reason?: string
}
```

## Loading
处理策略：
- 识别 loading。
- 等待。
- 定期截图和 Trace。
- 超时后返回 InterruptionTimeout。

不执行普通点击。

## Cutscene
可跳过剧情：
- 检测跳过按钮或提示。
- 执行 skipAction。
- 可选确认。
- 等待退出。

不可跳过剧情：
- 合法等待。
- 使用 maxDuration 防止无限等待。

## Dialogue
线性对话：
- 点击继续。
- 重复直到消失。

选择对话：
- SDK 不猜选择。
- Adapter 或 TaskHandler 明确指定选择策略。

## WaitState
例子：
- 匹配中。
- 等待队友。
- 倒计时。

处理：
- 等待。
- 检查失败提示。
- 超时后交给 Recovery 或返回 blocked。

## Phase 1 设计取舍
应实现：
- 数据模型预留。
- RuntimeState 可携带 overlays/interruption。
- 简单 Overlay 关闭可选。
- Loading 等待可选。

暂不实现：
- 完整 Dialogue/Choice。
- Tutorial。
- 复杂优先级调度。
- 多层弹窗栈。

## 错误处理
```text
OverlayUnhandled
OverlayHandlerFailed
InterruptionUnhandled
InterruptionTimeout
ChoiceStrategyMissing
StillActiveAfterHandling
```

## Trace 要求
记录：
- overlay_detected。
- interruption_detected。
- handler action。
- handler result。
- timeout。
- 处理前后截图。

## 边界情况
- Overlay 遮挡 BaseScene Anchor。
- 多个 Overlay 同时存在。
- 对话选择依赖任务上下文。
- Loading 与黑屏无法区分。
- 跳过剧情后还有确认框。
- 奖励弹窗连续出现多层。

## 测试点
- Overlay 识别优先于 BaseScene。
- 高优先级 Overlay 先处理。
- Loading 超时返回错误。
- ChoiceDialogue 无策略时报错。
- Handler 执行动作写入 Trace。

## 当前阶段
Phase 0：详细设计初版。

## 待确认问题
- Phase 1 是否实现 SimpleOverlayHandler。
- Loading 是否进入 Phase 1 MVP。
- Overlay 和 Interruption 是否共用 handler 接口。

## 关联文档
- [Scene System 设计](scene_system.md)
- [Recovery 设计](recovery.md)
- [运行时流程](../02_architecture/runtime_flow.md)
