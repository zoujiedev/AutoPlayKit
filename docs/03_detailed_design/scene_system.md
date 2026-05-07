# Scene System 详细设计

## 目的
定义 AutoPlayKit 如何建模、识别和解析游戏界面状态，包括 BaseScene、Overlay、Interruption、Anchor、Detector、SceneGraph 和 RuntimeState。

## 背景
游戏自动化不是线性脚本。运行时可能处于主界面、弹窗、加载、剧情、对话、网络异常和业务阻塞等多种状态。Scene System 需要提供清晰状态模型，避免所有情况都被粗暴塞进普通 Scene。

## 职责
Scene System 负责：
- 定义 BaseScene、Overlay、Interruption。
- 定义 Anchor 和 Detector 关联。
- 运行识别并生成候选结果。
- 根据候选结果解析 RuntimeState。
- 管理 SceneGraph。
- 为 Navigator 提供当前 Scene 和可达 Transition。
- 为 Trace 提供识别证据。

## 不负责
Scene System 不负责：
- 不执行动作。
- 不做路径搜索。
- 不管理任务业务逻辑。
- 不决定 Recovery 策略。
- 不直接访问平台截图 API。

## 核心概念
### BaseScene
主流程界面，如大厅、玩法选择、塔防入口、战斗中、结算页。

### Overlay
叠加在 BaseScene 之上的弹窗，如奖励、确认、活动广告。

### Interruption
打断主流程的状态，如加载、剧情、对话、匹配等待。

### Anchor
Scene、Overlay 或 Interruption 的识别证据定义。

### Detector
实际执行识别逻辑的组件，如 OCR、模板、颜色。

### SceneGraph
BaseScene 和 Transition 组成的有向图。

## 数据结构草案
```text
Scene {
  id: string
  name?: string
  anchors: Anchor[]
  matchPolicy: all | any | weighted
  transitions: Transition[]
  handler?: string
}

Overlay {
  id: string
  priority: number
  anchors: Anchor[]
  handler: OverlayHandler
}

Interruption {
  id: string
  priority: number
  type: loading | cutscene | dialogue | choice | wait | tutorial | custom
  anchors: Anchor[]
  handler: InterruptionHandler
}

Anchor {
  id: string
  detector: string
  region?: CoordinateSpec
  params: object
  weight?: number
  minConfidence?: number
}
```

## 匹配结果
```text
SceneMatch {
  id: string
  confidence: number
  evidence: DetectionResult[]
}

RuntimeState {
  baseScene?: SceneMatch
  overlays: SceneMatch[]
  interruption?: SceneMatch
  blockedReason?: BlockedReason
  conflicts: SceneMatch[]
}
```

## 匹配策略
Phase 1：
- `all`：所有 Anchor 命中。
- `any`：任意 Anchor 命中。
- 简单 confidence 平均或最小值。

后续：
- `weighted`。
- 多 Detector 融合。
- 互斥 Scene 组。
- LayoutProfile 条件匹配。

## 状态解析优先级
```text
SystemState > Interruption > Overlay > BaseScene
```

说明：
- SystemState 来自 Runtime/Safety，不完全由 Scene System 决定。
- Interruption 高于 Overlay，因为它通常阻止主流程继续。
- Overlay 可以有多个，并按 priority 处理。
- BaseScene 是导航和任务的基础。

## SceneGraph
```text
Transition {
  id: string
  from: string
  to: string | string[]
  action: ActionCommand
  expected?: ExpectedState
  cost?: number
  timeout?: Duration
  retryPolicy?: RetryPolicy
}
```

Phase 1：
- `from`、`to`、`action`、`timeout`。
- BFS 路径。

后续：
- 条件边。
- 权重边。
- 动态边。
- Recovery 边。

## Handler Scene
如果 Scene 配置 `handler`，Navigator 到达该 Scene 后不继续普通导航，而是返回 Handover，交给 TaskRunner。

这用于分离：
- 导航到塔防入口。
- 塔防内部任务执行。

## 数据流
```text
PerceptionSnapshot
  -> Detector[]
  -> DetectionResult[]
  -> SceneResolver
  -> RuntimeState
  -> Navigator / TaskRunner / Trace
```

## 错误处理
```text
SceneNotDetected
SceneConflict
LowConfidence
UnknownScene
OverlayUnhandled
InterruptionUnhandled
InvalidSceneGraph
TransitionTargetMissing
```

## 边界情况
- 多个 Scene 同时匹配。
- Overlay 遮挡 BaseScene Anchor。
- Loading 与黑屏无法区分。
- 语言或 UI 皮肤变化导致 OCR 不稳定。
- 活动入口轮播导致按钮位置变化。
- Handler Scene 无 Anchor，只能通过上一步 Transition 推断到达。

## Phase 1 设计取舍
应实现：
- BaseScene。
- Anchor。
- Detector 接口。
- SceneGraph。
- Handler Scene。
- 简单 Overlay/Interruption 预留。

暂不实现：
- 完整 Overlay 优先级系统。
- 复杂 Dialogue/Choice。
- weighted 匹配。
- 动态边。

## 测试点
- 单 Scene 精准匹配。
- 多 Anchor all/any 策略。
- 多 Scene 冲突返回明确结果。
- SceneGraph 中目标不存在时报错。
- Handler Scene 能触发 Handover。
- Overlay 存在时能优先输出 overlay 候选。

## 当前阶段
Phase 0：详细设计初版。

## 待确认问题
- Handler Scene 是否允许无 Anchor。
- Phase 1 是否实现 OverlayHandler。
- SceneMatch confidence 的计算策略。

## 关联文档
- [运行时流程](../02_architecture/runtime_flow.md)
- [Navigator 设计](navigator.md)
- [Game Adapter 设计](game_adapter.md)
