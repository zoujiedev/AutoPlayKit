# 详细设计目录

## 目的
本目录用于存放 AutoPlayKit 各核心模块的详细设计文档。

## 计划文档
- [perception.md](perception.md)：感知层设计。
- [window_context.md](window_context.md)：窗口上下文设计。
- [coordinate_system.md](coordinate_system.md)：坐标系统设计。
- [scene_system.md](scene_system.md)：场景系统设计。
- [navigator.md](navigator.md)：导航器设计。
- [action_executor.md](action_executor.md)：动作执行器设计。
- [task_runner.md](task_runner.md)：任务运行器设计。
- [interruption_overlay.md](interruption_overlay.md)：打断与弹窗系统设计。
- [recovery.md](recovery.md)：恢复系统设计。
- [trace_replay.md](trace_replay.md)：Trace 与 Replay 设计。
- [game_adapter.md](game_adapter.md)：Game Adapter 设计。
- [scheduler.md](scheduler.md)：任务调度设计。

## 详细设计模板
每个模块文档应包含：
- 目的。
- 背景。
- 职责。
- 不负责。
- 输入。
- 输出。
- 核心接口。
- 数据流。
- 错误处理。
- 边界情况。
- 测试点。
- 当前阶段。
- 待确认问题。
- 关联文档。

## 当前阶段
Phase 0。

当前已补充核心详细设计：窗口上下文、坐标系统、感知层、场景系统、导航器、动作执行器、任务运行器、打断与弹窗、恢复系统、Trace/Replay、Game Adapter、任务调度。

## 关联文档
- [需求澄清](../00_product/requirements.md)
- [核心术语](../00_product/glossary.md)
