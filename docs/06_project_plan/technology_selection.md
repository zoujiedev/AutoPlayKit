# 技术选型汇总

## 目的
集中记录 Phase 1 的技术选型，说明哪些由用户明确确认，哪些按主流工程默认方案采用。

## 背景
用户明确要求：需要人工选择时必须列出优缺点，不确定项必须询问。当前仅对核心实现语言进行了人工确认；其他技术项按主流、稳妥、符合 Rust/Windows 优先目标的方案推进。

## 人工确认项
| 项 | 选择 | 状态 |
| --- | --- | --- |
| 核心 SDK 实现语言 | Rust | 用户已确认 |

## 主流默认选型
| 项 | 选择 | 理由 |
| --- | --- | --- |
| 项目结构 | Cargo workspace 多 crate | 隔离 core、Windows Provider、OpenCV Provider、CLI |
| API 策略 | 同步 API 优先 | Phase 1 顺序闭环更简单 |
| 错误处理 | thiserror + 模块化 Error enum | SDK 公共 API 需要结构化错误 |
| 序列化 | serde + serde_json | Trace JSONL、metadata、fixtures 都适用 |
| 测试 | Rust built-in test + rstest + tempfile | 主流、轻量、适合参数化和临时目录测试 |
| 日志 | tracing + tracing-subscriber | Rust 结构化日志主流方案 |
| CLI | clap | Rust CLI 标准方案 |
| Windows API | windows crate | Rust 原生 Windows API 绑定 |
| Windows 输入 | Win32 SendInput | 普通前台输入的主流方案 |
| Windows 截图 | Win32 / Windows Graphics Capture 路线 | 与 Windows 优先和 WindowContext 设计一致 |
| OCR | Windows OCR Provider | 与 Windows PC 优先一致 |
| Template Matching | OpenCV Rust 绑定 | 成熟图像处理能力，适合真实模板匹配 |
| Trace 存储 | JSONL + screenshots | 简单、透明、便于后续 Replay |

## 不确定但不阻塞项
- 第一阶段真实 demo 窗口选择。
- OpenCV 本机安装方式和 CI 策略。

这些问题不阻塞 Rust workspace、core、Fake Provider、FileSnapshotProvider、Trace、SceneResolver 和 Navigator 的开发。

## 当前结论
Phase 1 技术路线已足够明确，可以进入代码骨架初始化。

## 关联文档
- [ADR-0005](../07_decisions/ADR-0005-implementation-language.md)
- [ADR-0010](../07_decisions/ADR-0010-rust-mainstream-stack.md)
- [Phase 1 实现方案](phase1_implementation_plan.md)
