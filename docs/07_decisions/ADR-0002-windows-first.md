# ADR-0002: 第一优先支持 Windows PC

## 状态
Accepted

## 背景
AutoPlayKit 的第一验证领域是 PC 游戏塔防流程。参考项目也主要基于 Windows 截图、OCR 和键鼠输入。若一开始追求多平台，会增加 Perception、ActionExecutor、窗口管理和权限模型的复杂度。

## 决策
第一优先平台为 Windows PC。

Phase 1 优先支持：
- Windows 窗口或无边框窗口截图。
- 前台目标窗口操作。
- 普通键鼠输入。

## 影响
正面影响：
- 降低第一阶段实现复杂度。
- 更贴近参考项目和目标验证场景。
- 便于先打磨核心 SDK 抽象。

负面影响：
- Android、模拟器、其他桌面系统后置。

## 替代方案
- 多平台抽象先行：更通用，但第一阶段成本高。
- Android/模拟器优先：适合手游，但与当前塔防 PC 场景不匹配。

## 关联文档
- [需求澄清](../00_product/requirements.md)
- [阶段计划](../06_project_plan/phase_plan.md)
