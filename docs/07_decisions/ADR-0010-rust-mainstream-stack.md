# ADR-0010: Phase 1 使用 Rust 主流工程栈

## 状态
Accepted

## 背景
用户确认核心语言后，其他技术选型按主流、稳妥方案推进，不再逐项人工确认。

## 决策
Phase 1 使用以下 Rust 主流工程栈：

- 同步 API 优先。
- 错误处理：`thiserror` + 模块化 Error enum。
- 序列化：`serde` + `serde_json`。
- 测试：Rust built-in test + `rstest` + `tempfile`。
- 日志：`tracing` + `tracing-subscriber`。
- CLI：`clap`。
- Windows API：`windows` crate。
- 输入：Win32 `SendInput`。
- 截图：Win32 / Windows Graphics Capture 路线。
- OCR：Windows OCR Provider。
- Template Matching：OpenCV Rust 绑定。

## 影响
正面影响：
- 技术栈稳定、社区主流。
- 和 Windows PC 优先目标一致。
- 便于形成长期 SDK 和 Provider 架构。

负面影响：
- OpenCV 和 Windows OCR 会提高环境准备复杂度。
- Windows Provider 需要更多平台专项测试。

## 关联文档
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
