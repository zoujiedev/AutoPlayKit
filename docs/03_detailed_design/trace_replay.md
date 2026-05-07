# Trace 与 Replay 详细设计

## 目的
定义 AutoPlayKit 如何记录自动化执行过程，并为后续离线调试、识别器回放和失败分析提供数据基础。

## 背景
游戏自动化最难的问题之一是调试。动作失败后，如果没有截图、识别证据、决策依据和错误链路，很难判断是识别错、坐标错、窗口状态错，还是任务策略错。因此 Trace 从 Phase 1 就必须是核心能力。

## 职责
Trace 模块负责：
- 记录运行时关键事件。
- 保存或引用截图。
- 记录 Detector 输入和输出。
- 记录坐标转换。
- 记录 Action 和 Verification。
- 记录错误和 Recovery。
- 为后续 Replay 提供足够数据。

Replay 模块负责：
- 后续基于 Trace 或截图离线运行 Detector。
- 重放 SceneResolver 决策。
- 对比新旧识别逻辑。

## 不负责
Trace 不负责：
- 不做实时可视化 UI。
- 不决定 Recovery。
- 不修改执行流程。
- Phase 1 不要求完整 Replay 引擎。

## Trace 存储结构
Phase 1 建议：
```text
traces/
  run-YYYYMMDD-HHMMSS-<id>/
    events.jsonl
    screenshots/
      000001.png
      000002.png
    metadata.json
```

优点：
- 简单透明。
- 容易人工检查。
- 便于后续 Replay。

## TraceEvent
```text
TraceEvent {
  id: string
  runId: string
  timestamp: string
  type: string
  level: debug | info | warn | error
  data: object
  screenshotId?: string
  parentEventId?: string
}
```

## 事件类型
Phase 1 至少支持：
- `runtime_started`
- `window_resolved`
- `snapshot_captured`
- `detection_completed`
- `state_resolved`
- `navigation_started`
- `path_planned`
- `action_started`
- `action_completed`
- `verification_completed`
- `handover_triggered`
- `task_started`
- `task_completed`
- `runtime_failed`

Phase 2+：
- `overlay_detected`
- `interruption_detected`
- `recovery_started`
- `recovery_completed`
- `blocked_reason_detected`

## 截图记录
截图策略：
- 每次关键识别保存截图。
- Action 前后可按配置保存截图。
- 失败时必须保存截图。

截图事件应记录：
- screenshot id。
- 文件路径。
- 捕获区域。
- 坐标空间。
- 窗口上下文摘要。

## 坐标转换记录
每个 Action 应记录：
- 原始 CoordinateSpec。
- LayoutProfile。
- WindowContext 摘要。
- 转换后的 Screen 坐标。
- 是否越界。

这对排查多分辨率问题非常关键。

## Detector 记录
每次 Detector 应记录：
- detector id。
- detector type。
- 输入区域。
- matched。
- confidence。
- evidence。
- raw output。

OCR 可记录原始文本。模板匹配可记录匹配分数和区域。

## Replay 数据要求
Phase 1 虽不实现完整 Replay，但 Trace 必须满足后续 Replay：
- 保留截图文件。
- 保留 Detector 输入区域和参数。
- 保留识别输出。
- 保留 SceneResolver 决策。
- 保留 SDK/Adapter 版本。

## TraceSink 扩展
Phase 1：
- FileTraceSink。

后续：
- SQLiteTraceSink。
- RemoteTraceSink。
- VisualTraceViewer。

## 错误处理
Trace 写入失败不能静默吞掉。

Phase 1 策略：
- Trace 初始化失败：Runtime 启动失败。
- 单个事件写入失败：返回 TraceError 或至少提升为 runtime warning。
- 截图保存失败：事件仍写入，但标记 screenshot missing。

## 边界情况
- Trace 文件过大。
- 截图频率太高影响性能。
- 程序异常退出导致 events.jsonl 未完整关闭。
- 截图包含敏感信息。
- 多任务并发时事件关联。

## 测试点
- 创建 run 目录。
- 写入 JSONL 事件。
- 保存截图并关联事件。
- Action 坐标转换能进入 Trace。
- 失败事件包含错误类型和截图。
- JSONL 每行可独立解析。

## 当前阶段
Phase 0：详细设计初版。

Phase 1 应实现 FileTraceSink 和基础事件模型，不实现完整 Replay。

## 待确认问题
- Trace 默认是否保存每次识别截图，还是只保存失败截图。
- 是否默认记录 OCR raw output。
- Trace 是否需要脱敏策略。

## 关联文档
- [数据流](../02_architecture/data_flow.md)
- [Navigator 设计](navigator.md)
- [测试策略](../05_testing/test_strategy.md)
