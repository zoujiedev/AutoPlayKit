# ADR-0009: 使用 Cargo workspace 多 crate 结构

## 状态
Accepted

## 背景
AutoPlayKit 需要隔离核心 SDK、Windows 平台能力、OpenCV 视觉能力和 CLI。如果使用单 crate，Windows 和 OpenCV 依赖会污染核心 SDK，也不利于后续扩展其他 Provider。

## 决策
Phase 1 使用 Cargo workspace 多 crate 结构：

```text
crates/
  autoplaykit-core/
  autoplaykit-windows/
  autoplaykit-vision-opencv/
  autoplaykit-cli/
```

## 影响
正面影响：
- 核心 SDK 不直接依赖 Windows 或 OpenCV。
- Provider 边界清晰。
- 后续可以新增 OCR、ADB、硬件输入等 crate。

负面影响：
- 初始工程结构比单 crate 复杂。
- crate 间 API 边界需要更严格维护。

## 关联文档
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
