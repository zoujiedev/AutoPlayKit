# ADR-0008: Phase 1 不承诺支持独占全屏

## 状态
Accepted

## 背景
AutoPlayKit 需要避免固定分辨率和固定窗口状态依赖，但独占全屏截图和输入在 Windows 上可能涉及更复杂的捕获路径和兼容性问题。Phase 1 的核心目标是验证 SDK 闭环，不应被独占全屏兼容拖慢。

## 决策
Phase 1 支持：
- 窗口模式。
- 无边框窗口模式。
- fullscreen-like 无边框窗口。

Phase 1 不承诺支持：
- 独占全屏。

独占全屏作为后续 Provider 能力评估，不进入 Phase 1 验收标准。

## 影响
正面影响：
- 降低第一阶段系统兼容风险。
- 聚焦核心 SDK 抽象。
- 与 WindowContext 和 Client 坐标设计保持一致。

负面影响：
- 某些只支持独占全屏的游戏无法作为 Phase 1 验证对象。

## 替代方案
- Phase 1 尝试支持独占全屏：覆盖面更广，但技术风险高。
- 只支持静态截图：实现更快，但不能验证真实窗口链路。

## 关联文档
- [WindowContext 详细设计](../03_detailed_design/window_context.md)
- [Perception 详细设计](../03_detailed_design/perception.md)
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
