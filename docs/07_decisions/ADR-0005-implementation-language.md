# ADR-0005: Phase 1 使用 Rust 实现核心 SDK

## 状态
Accepted

## 背景
AutoPlayKit 第一阶段需要验证通用 SDK 抽象，同时也要面向 Windows PC 的截图、OCR、输入和图像识别能力。用户已明确确认 Phase 1 核心 SDK 使用 Rust。

## 决策
Phase 1 使用 Rust 实现核心 SDK。

项目采用 Cargo workspace 多 crate 结构，将核心 SDK、Windows Provider、OpenCV 视觉能力和 CLI 分离：

```text
crates/
  autoplaykit-core/
  autoplaykit-windows/
  autoplaykit-vision-opencv/
  autoplaykit-cli/
```

## 影响
正面影响：
- Windows 系统能力接入更直接。
- 适合实现截图、输入、OCR、图像处理等底层能力。
- 性能和类型约束更强。
- 多 crate 能隔离核心逻辑和平台依赖。

负面影响：
- API 迭代速度慢于 TypeScript。
- OpenCV、Windows OCR 等依赖会提高 Phase 1 构建复杂度。
- 后续如果要做 GUI 或 Web 工具，可能需要额外技术栈。

## 替代方案
- TypeScript：API 打磨快，但 Windows 底层能力需要依赖原生扩展。
- Python：CV/OCR 原型快，但长期 SDK 工程化和分发较弱。

## 关联文档
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
- [SDK API 草案](../04_api/sdk_api_draft.md)
