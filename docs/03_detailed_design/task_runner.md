# TaskRunner 详细设计

## 目的
定义 AutoPlayKit 在到达 handler Scene 后如何移交控制权、执行任务处理器、管理任务上下文、返回任务结果。

## 背景
导航解决“如何到达目标界面”，任务处理器解决“到达后做什么”。二者必须分离。比如导航到塔防入口是 Navigator 的职责，打一局塔防或执行塔防准备动作是 TaskHandler 的职责。

## 职责
TaskRunner 负责：
- 根据 Handover 启动对应 TaskHandler。
- 创建 TaskContext。
- 执行任务生命周期。
- 检查 precondition。
- 驱动任务步骤。
- 处理任务超时、取消和失败。
- 记录任务 Trace。
- 返回 TaskResult。

## 不负责
TaskRunner 不负责：
- 不规划 SceneGraph 路径。
- 不实现具体游戏任务策略。
- 不直接操作底层输入。
- 不实现 Detector 算法。
- 不把领域数据写入 SDK 核心。

## 输入
```text
TaskRunRequest {
  handlerId: string
  sceneId: string
  taskId?: string
  params?: object
  timeout?: Duration
}
```

## 输出
```text
TaskResult {
  status: success | failed | blocked | cancelled | timeout
  handlerId: string
  sceneId: string
  reason?: string
  blockedReason?: BlockedReason
  error?: TaskError
}
```

## TaskContext
```text
TaskContext {
  runtime: RuntimeContext
  window: WindowContext
  perception: PerceptionProvider
  action: ActionExecutor
  navigator: Navigator
  trace: TraceWriter
  adapterData?: object
}
```

TaskHandler 可以使用 SDK 提供的能力，但不应绕过 ActionExecutor 或 CoordinateTransformer。

## TaskHandler 模型
Phase 1：
```text
TaskHandler.run(context, params) -> TaskResult
```

Phase 2：
```text
TaskHandler {
  precondition(context) -> CheckResult
  step(context) -> StepResult
  successCondition(context) -> CheckResult
  fallback(context, error) -> TaskResult
}
```

Phase 3+：
- 状态机。
- 行为树可选。
- 领域策略驱动。

## 生命周期
```text
handover received
  -> resolve handler
  -> create TaskContext
  -> trace task_started
  -> check precondition
  -> run handler
  -> verify result
  -> trace task_completed / task_failed
```

## BlockedReason
TaskRunner 应支持任务返回业务阻塞：
- 体力不足。
- 次数用完。
- 背包满。
- 等级不足。
- 活动未开放。

这类结果不是系统错误，应该返回 `blocked`。

## 与 Navigator 的关系
TaskHandler 内部允许调用 Navigator：
- 返回上级界面。
- 跳转到领奖界面。
- 从异常界面回到任务界面。

但 TaskHandler 不应自行解析 SceneGraph。

## 错误处理
```text
HandlerNotFound
PreconditionFailed
TaskStepFailed
TaskTimeout
TaskCancelled
TaskBlocked
TaskVerificationFailed
```

## Trace 要求
TaskRunner 记录：
- task_started。
- precondition result。
- task step。
- task action。
- blocked reason。
- task result。
- task error。

## 边界情况
- 到达 handler Scene 但 handler 不存在。
- handler Scene 无 Anchor。
- 任务执行中出现 Overlay。
- 任务执行中窗口失焦。
- 任务执行中需要重新导航。
- 任务已完成，重复执行可能有副作用。

## Phase 1 设计取舍
应实现：
- 简单 TaskHandler 注册和运行。
- TaskContext。
- TaskResult。
- task_started/task_completed Trace。

暂不实现：
- 完整状态机。
- 行为树。
- 幂等 checkpoint。
- 复杂业务阻塞分类。

## 测试点
- Handover 后正确找到 handler。
- handler 缺失返回错误。
- TaskHandler 成功返回 success。
- TaskHandler 抛错或失败写入 Trace。
- FakeActionExecutor 下可测试任务流程。

## 当前阶段
Phase 0：详细设计初版。

## 待确认问题
- Phase 1 TaskHandler 是否允许异步。
- TaskContext 是否暴露 Navigator。
- Task blocked 是否进入 Phase 1 最小结果模型。

## 关联文档
- [Navigator 设计](navigator.md)
- [Game Adapter 设计](game_adapter.md)
- [运行时流程](../02_architecture/runtime_flow.md)
