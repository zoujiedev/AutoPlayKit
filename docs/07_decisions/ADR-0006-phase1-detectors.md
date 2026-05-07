# ADR-0006: Phase 1 首批实现 OCR 和 Template Detector

## 状态
Accepted

## 背景
Phase 1 需要至少两类 Detector 来验证识别接口、SceneResolver、Trace 和静态/真实窗口测试。用户已确认首批 Detector 使用 OCR + Template。

## 决策
Phase 1 首批实现：
- OCR Detector。
- Template Detector。

OCR 通过 `autoplaykit-windows` 中的 Windows OCR Provider 实现。Template Matching 通过 `autoplaykit-vision-opencv` 中的 OpenCV Rust 绑定实现。

## 影响
正面影响：
- 更贴近真实游戏 UI 识别。
- OCR 适合识别按钮文字、菜单、任务名。
- Template 适合识别图标、固定按钮和非文字 UI。
- 能更充分验证真实 Adapter 的可用性。

负面影响：
- Windows OCR 和 OpenCV 会提高 Phase 1 依赖和环境复杂度。
- 测试需要 FakeOcrProvider 和 fixture，避免所有测试依赖真实系统 OCR。
- OpenCV 在 Windows 上需要明确安装和构建说明。

## 替代方案
- Color + Template：依赖更少，但文字 UI 能力弱。
- Color + OCR：缺少图标/按钮模板识别能力。

## 关联文档
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
- [Perception 详细设计](../03_detailed_design/perception.md)
- [Scene System 详细设计](../03_detailed_design/scene_system.md)
