# 非功能需求

## 目的
定义 AutoPlayKit 在可维护性、可测试性、可观测性、可靠性、安全边界、兼容性和扩展性方面的要求。

## 背景
AutoPlayKit 是通用自动化 SDK，不是一次性脚本。非功能需求决定了架构是否能长期演进，也决定了 Phase 1 是否能为后续阶段打下稳定基础。

## 可维护性
要求：
- 模块边界清晰，Game Adapter 不污染 SDK 核心。
- Provider、Detector、ActionExecutor、TraceSink 可替换。
- 所有设计决策进入 ADR。
- 所有阶段范围在文档中明确。

Phase 1 验收：
- 核心模块按实现方案目录组织。
- Adapter 校验独立于 Runtime。
- Fake Provider 和真实 Provider 使用同一接口。

## 可测试性
要求：
- 核心逻辑可脱离真实游戏测试。
- Pathfinder、坐标转换、SceneResolver、Adapter 校验必须可单元测试。
- Detector 可基于静态截图测试。
- ActionExecutor 可用 Fake 实现测试。

Phase 1 验收：
- 不依赖真实窗口即可跑通静态 Demo。
- FakeActionExecutor 可验证 Navigator.goTo。

## 可观测性
要求：
- Trace 默认启用。
- 每次关键识别、动作、验证和错误都应进入 Trace。
- 坐标转换前后必须可追踪。
- 失败时必须有结构化错误和截图证据。

Phase 1 验收：
- 生成 metadata.json。
- 生成 events.jsonl。
- 失败事件包含错误类型。
- 关键截图可关联 TraceEvent。

## 可靠性
要求：
- 不能无限重试。
- 不能在窗口失焦时继续输入。
- 导航失败必须明确返回错误。
- Recovery 和 Interruption 不能混用。

Phase 1 验收：
- 窗口失焦时 ActionExecutor 拒绝输入。
- 无路径时返回 PathNotFound。
- Transition 验证失败写 Trace。

## 兼容性
要求：
- 不强制固定桌面分辨率。
- 不强制固定游戏分辨率。
- 坐标必须声明 CoordinateSpace。
- Phase 1 支持窗口/无边框/fullscreen-like，不承诺独占全屏。

Phase 1 验收：
- Normalized 坐标在不同客户区尺寸下转换正确。
- Client 坐标转 Screen 坐标正确。
- Design 坐标经过 LayoutProfile 转换。

## 安全边界
要求：
- 不提供绕过反作弊、隐藏输入、进程注入、内存篡改、网络协议伪造。
- Phase 1 只使用普通截图和普通输入。
- 不在目标窗口失焦时输入。

Phase 1 验收：
- ActionExecutor 执行前检查窗口状态。
- 文档和 API 不出现侵入式能力入口。

## 性能
要求：
- Phase 1 不追求高性能帧级识别。
- 截图和检测应足够支撑静态 Demo 和基础窗口 Demo。
- 后续可通过 Provider 优化。

Phase 1 验收：
- 单次静态截图识别可在可接受时间内完成。
- Trace 写入不阻塞核心测试。

## 扩展性
要求：
- 后续可增加 OCR、ADB、硬件输入、Replay、配置 DSL。
- 新 Adapter 不应要求修改 SDK 核心。
- Trace schema 应带版本。

Phase 1 验收：
- Provider 接口存在。
- Adapter API 可注册新游戏。
- Trace metadata 包含 schema version。

## 当前阶段
Phase 0。

## 关联文档
- [需求澄清](requirements.md)
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
- [ADR-0004 坐标空间强制声明](../07_decisions/ADR-0004-coordinate-space-required.md)
