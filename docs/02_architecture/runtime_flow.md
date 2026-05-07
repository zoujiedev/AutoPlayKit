# AutoPlayKit 运行时流程

## 目的
定义 AutoPlayKit 在执行一次导航或任务时的标准运行流程，明确各模块的调用顺序、结果校验、打断处理和失败恢复入口。

## 背景
游戏自动化不能假设流程线性。真实运行中可能出现窗口失焦、加载动画、剧情、弹窗、对话、网络错误、业务阻塞和未知界面。运行时流程必须从第一阶段就为这些状态预留处理点。

## 主循环概览
```text
1. Resolve WindowContext
2. Safety Check
3. Capture Snapshot
4. Run Recognition
5. Resolve Runtime State
6. Handle Interruption / Overlay
7. Execute Navigation or Task Step
8. Verify Result
9. Recover if Needed
10. Write Trace
```

## 标准流程
### 1. Resolve WindowContext
输入：
- 目标窗口标识，如标题、进程、句柄或 Adapter 声明。

输出：
- `WindowContext`。

职责：
- 定位目标窗口。
- 获取窗口矩形、客户区、DPI、显示器、窗口模式。
- 建立坐标转换基准。

失败：
- 目标窗口不存在。
- 窗口最小化。
- 无法获取客户区。

### 2. Safety Check
检查：
- 目标窗口是否仍然存在。
- 目标窗口是否在前台。
- 是否触发停止信号。
- 是否超过最大运行时间。
- 连续失败次数是否超过阈值。

Phase 1 原则：
- 只支持前台目标窗口。
- 失焦时暂停或失败，不继续执行输入。

### 3. Capture Snapshot
输入：
- `WindowContext`。
- 需要捕获的区域。

输出：
- `PerceptionSnapshot`。

内容：
- 截图引用。
- 捕获区域。
- 坐标空间。
- 时间戳。
- 窗口元信息。

### 4. Run Recognition
输入：
- `PerceptionSnapshot`。
- Adapter 注册的 Detectors。

输出：
- `RecognitionResult`。

内容：
- Scene 候选。
- Overlay 候选。
- Interruption 候选。
- Anchor 证据。
- 置信度。

### 5. Resolve Runtime State
根据识别结果解析当前状态：

```text
RuntimeState {
  baseScene?: SceneMatch
  overlays: OverlayMatch[]
  interruption?: InterruptionMatch
  blockedReason?: BlockedReason
  systemState?: SystemState
}
```

优先级：
```text
SystemState > Interruption > Overlay > BaseScene
```

说明：
- 系统状态影响安全执行。
- Interruption 是流程打断，优先处理。
- Overlay 可以叠加在 BaseScene 上。
- BaseScene 用于导航和任务。

### 6. Handle Interruption / Overlay
如果存在高优先级 Interruption：
- Loading：等待并持续 Trace。
- SkippableCutscene：执行跳过动作。
- Dialogue：按策略继续或选择。
- WaitState：等待或重试。

如果存在 Overlay：
- 根据优先级处理，如确认、关闭、领奖、重连提示。

Phase 1：
- 只预留接口。
- 可实现简单 Overlay 关闭和 Loading 等待。

### 7. Execute Navigation or Task Step
如果当前处于导航模式：
- Navigator 根据当前 BaseScene 和目标 Scene 规划路径。
- 选择下一条 Transition。
- 执行 Transition 的 Action。

如果当前处于任务模式：
- TaskRunner 调用当前 TaskHandler 的下一步。

如果当前 BaseScene 是 handler Scene：
- Runtime 将控制权移交 TaskRunner。

### 8. Verify Result
每次 Action 或 Task Step 后必须验证：
- 是否到达预期 Scene。
- Overlay 是否消失。
- Interruption 是否结束。
- Task success condition 是否满足。
- 是否出现 BlockedReason。

Phase 1：
- Transition 后验证目标 Scene。
- TaskHandler 可以只返回 success/failure。

### 9. Recover if Needed
恢复层级：
```text
Action retry
Transition retry
Scene recovery
Task fallback
Global recovery
```

恢复失败后：
- 返回结构化错误。
- 写入 Trace。
- 停止当前任务或导航。

### 10. Write Trace
每个循环步骤写入 Trace：
- 当前窗口。
- 截图引用。
- 识别结果。
- 决策依据。
- 动作。
- 验证结果。
- 错误和恢复。

## 导航流程
```text
navigator.goTo(targetScene)
  -> identify current BaseScene
  -> find path in SceneGraph
  -> for each Transition:
       safety check
       capture
       handle overlays/interruptions
       execute action
       wait
       verify target scene
       trace
  -> if handler scene:
       return Handover
```

## 任务接管流程
```text
Runtime reaches handler Scene
  -> create TaskContext
  -> TaskRunner starts TaskHandler
  -> TaskHandler checks precondition
  -> loop task steps
  -> verify success condition
  -> return TaskResult
```

## 错误出口
运行时错误应区分：
- `SystemError`：窗口丢失、截图失败、输入失败。
- `RecognitionError`：识别失败或多候选冲突。
- `NavigationError`：无路径、跳转失败、目标验证失败。
- `TaskError`：任务步骤失败。
- `BlockedError`：业务条件不满足。
- `InterruptedError`：被用户停止或超时。

## 当前阶段
Phase 0：运行时流程初版。

## 待确认问题
- Phase 1 的错误类型是否先做最小集合。
- Overlay 处理是否进入 Phase 1 MVP。
- TaskHandler 是否采用同步步骤模型还是异步状态机模型。

## 关联文档
- [总体架构](overview.md)
- [模块地图](module_map.md)
- [测试策略](../05_testing/test_strategy.md)
