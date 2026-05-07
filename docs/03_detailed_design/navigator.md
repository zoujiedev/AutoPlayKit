# Navigator 详细设计

## 目的
定义 AutoPlayKit 如何基于 SceneGraph 从当前 Scene 导航到目标 Scene，并在每一步执行后验证结果、记录 Trace、触发任务接管或恢复。

## 背景
用户提出的核心抽象是“当前界面是什么、每个界面能做什么、能跳到哪、如何规划到塔防模式界面”。Navigator 就是这一抽象的执行者。它必须和具体游戏业务分离，只处理通用界面图导航。

## 职责
Navigator 负责：
- 获取当前 BaseScene。
- 在 SceneGraph 中查找到目标 Scene 的路径。
- 执行路径中的 Transition。
- 每步动作后验证是否到达预期 Scene。
- 遇到 handler Scene 时返回 Handover。
- 将导航过程写入 Trace。
- 在失败时返回结构化 NavigationError。

## 不负责
Navigator 不负责：
- 不实现具体 Detector。
- 不执行底层键鼠输入细节。
- 不处理具体任务业务。
- 不做复杂游戏内空间寻路。
- 不决定业务分支选择。

## 输入
```text
NavigateRequest {
  targetSceneId: string
  startSceneHint?: string
  maxSteps?: number
  timeout?: Duration
}
```

依赖：
- RuntimeContext。
- SceneGraph。
- SceneResolver。
- ActionExecutor。
- CoordinateTransformer。
- TraceWriter。
- RecoveryManager。

## 输出
```text
NavigateResult {
  status: success | handover | failed
  currentScene?: string
  targetScene: string
  handler?: string
  traceId: string
  error?: NavigationError
}
```

## 核心流程
```text
goTo(target)
  -> resolve current RuntimeState
  -> require baseScene
  -> if current == target: success or handover
  -> find path
  -> for each transition:
       safety check
       handle overlay/interruption if available
       execute action
       wait postDelay or until expected
       verify target scene
       write trace
       if handler scene: handover
  -> success
```

## 路径规划
Phase 1：
- 使用 BFS。
- 每条 Transition cost 视为相同。
- 目标必须在 SceneGraph 中存在。

Phase 3+：
- Dijkstra 支持 cost。
- 条件边。
- 动态边。
- Recovery 边。
- 黑名单/禁用边。

## Transition 执行
Transition 包含：
```text
Transition {
  id: string
  from: string
  to: string | string[]
  action: ActionCommand
  postDelay?: Duration
  timeout?: Duration
  retryPolicy?: RetryPolicy
}
```

执行顺序：
1. 将 Action 坐标转换为 ActionExecutor 所需空间。
2. 写入 `action_started` Trace。
3. 执行动作。
4. 写入 `action_completed` Trace。
5. 等待 UI 响应。
6. 重新识别并验证目标。

## 目标验证
验证方式：
- 默认验证 `to` Scene。
- 如果 `to` 是多个候选，任一匹配即可。
- 如果目标 Scene 是无 Anchor 的 handler Scene，Phase 1 可允许通过 Transition 推断到达，但必须记录为低证据到达。

后续增强：
- 自定义 expected condition。
- Overlay 消失条件。
- Interruption 结束条件。

## Handover
当目标或中间 Scene 存在 `handler`：
```text
NavigateResult {
  status: handover
  currentScene: sceneId
  handler: handlerId
}
```

Runtime 随后创建 TaskContext 并交给 TaskRunner。

## 错误处理
```text
StartSceneUnknown
TargetSceneMissing
PathNotFound
TransitionActionFailed
TransitionVerifyFailed
MaxStepsExceeded
NavigationTimeout
InterruptedByOverlay
InterruptedBySystemState
```

## Recovery 交互
Phase 1：
- 失败即返回错误并写 Trace。

Phase 2：
- Transition-level retry。
- Scene-level recovery。
- 失败后尝试重新识别当前 Scene。

Navigator 不应直接写死恢复动作，如 ESC/Space，这些应来自 Adapter 或 RecoveryStrategy。

## Trace 要求
Navigator 至少记录：
- 起点 Scene。
- 目标 Scene。
- 规划路径。
- 每条 Transition。
- ActionCommand。
- ActionResult。
- 验证截图和识别结果。
- 导航失败原因。
- Handover 事件。

## 边界情况
- 当前 Scene 无法识别。
- 当前 Scene 和目标 Scene 相同但目标是 handler。
- 多条路径都可达。
- 点击后进入非预期 Scene。
- 点击后出现 Overlay 或 Loading。
- 目标 Scene 无 Anchor。
- SceneGraph 中存在环。

## 测试点
- BFS 返回最短路径。
- 无路径返回 PathNotFound。
- handler Scene 触发 Handover。
- Transition 验证失败返回错误。
- SceneGraph 环不会导致死循环。
- FakeActionExecutor 下可纯单元测试导航。

## 当前阶段
Phase 0：详细设计初版。

Phase 1 应实现 BFS Navigator 和基础 Handover。

## 待确认问题
- 无 Anchor handler Scene 是否允许作为 Phase 1 规则。
- Transition 验证默认 timeout。
- Phase 1 是否实现 retryPolicy。

## 关联文档
- [Scene System 设计](scene_system.md)
- [运行时流程](../02_architecture/runtime_flow.md)
- [Trace/Replay 设计](trace_replay.md)
