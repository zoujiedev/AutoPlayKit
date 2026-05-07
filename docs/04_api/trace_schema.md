# Trace Schema

## 目的
定义 AutoPlayKit Phase 1 Trace 的文件结构和事件字段，为执行调试和后续 Replay 提供稳定基础。

## 背景
Trace 是核心能力。Phase 1 不实现完整 Replay，但必须记录足够的信息，支持后续离线分析和 Detector Replay。

## 存储结构
```text
traces/
  run-YYYYMMDD-HHMMSS-<runId>/
    metadata.json
    events.jsonl
    screenshots/
      000001.png
      000002.png
```

## metadata.json
```text
{
  "runId": "string",
  "startedAt": "ISO-8601",
  "sdkVersion": "string",
  "adapter": {
    "id": "string",
    "version": "string"
  },
  "platform": {
    "os": "string",
    "arch": "string"
  }
}
```

## TraceEvent
```text
{
  "id": "string",
  "runId": "string",
  "timestamp": "ISO-8601",
  "type": "string",
  "level": "debug | info | warn | error",
  "data": {},
  "screenshotId": "string?",
  "parentEventId": "string?"
}
```

## Phase 1 事件类型
```text
runtime_started
window_resolved
snapshot_captured
detection_completed
state_resolved
navigation_started
path_planned
action_started
action_completed
verification_completed
handover_triggered
task_started
task_completed
runtime_failed
```

## snapshot_captured data
```text
{
  "snapshotId": "string",
  "imageRef": "screenshots/000001.png",
  "region": "CoordinateSpec",
  "actualRegion": "CoordinateSpec",
  "window": "WindowContextSummary"
}
```

## detection_completed data
```text
{
  "detectorId": "string",
  "detectorType": "text | color | template | custom",
  "anchorId": "string",
  "matched": true,
  "confidence": 0.92,
  "region": "CoordinateSpec",
  "evidence": {},
  "rawOutput": {}
}
```

## action_started / action_completed data
```text
{
  "actionId": "string",
  "command": "ActionCommand",
  "convertedTarget": "CoordinateSpec<Screen>",
  "backend": "string",
  "result": "ActionResult?"
}
```

## runtime_failed data
```text
{
  "error": "AutoPlayKitError"
}
```

## Schema 版本
Phase 1 应在 metadata 中记录：
```text
traceSchemaVersion: "0.1"
```

## 当前阶段
Phase 0：Schema 草案。

## 待确认问题
- 是否记录完整 WindowContext 还是摘要。
- rawOutput 是否默认开启。
- screenshotId 是否必须对应文件存在。

## 关联文档
- [Trace/Replay 详细设计](../03_detailed_design/trace_replay.md)
- [错误模型](error_model.md)
