# ADR-0007: Phase 1 Trace 使用 JSONL 和截图目录

## 状态
Accepted

## 背景
Trace 是 Phase 1 核心能力。需要一种简单、透明、易调试、便于后续 Replay 的存储方式。候选包括 JSONL + 图片文件、SQLite + 图片文件、目录化事件文件。

## 决策
Phase 1 Trace 使用：

```text
traces/
  run-YYYYMMDD-HHMMSS-<runId>/
    metadata.json
    events.jsonl
    screenshots/
```

## 影响
正面影响：
- 实现简单。
- 每行事件可独立解析。
- 人工检查方便。
- 与截图文件关联直接。
- 后续可迁移到 SQLite 或可视化工具。

负面影响：
- 查询能力弱。
- 大规模 Trace 管理能力有限。
- 并发写入需要额外处理。

## 替代方案
- SQLite：查询强，但实现和调试复杂度更高。
- 目录化事件文件：结构清晰，但事件顺序和解析成本更高。

## 关联文档
- [Trace Schema](../04_api/trace_schema.md)
- [Trace/Replay 详细设计](../03_detailed_design/trace_replay.md)
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
