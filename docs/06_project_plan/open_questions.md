# AutoPlayKit 开放问题

## 目的
集中记录尚未关闭的产品、架构和实现决策，避免隐含假设进入开发。

## 当前开放问题

说明：核心语言已由用户确认，其他技术项按主流默认方案记录在 [技术选型汇总](technology_selection.md) 和 ADR 中。当前只保留不阻塞开发的产品/环境问题。

### OQ-0001：第一版实现语言
状态：Closed

候选：
- TypeScript：SDK API 表达力强，生态好。
- Rust：系统能力强，适合 Windows 和性能敏感模块。
- Python：CV/OCR 原型快，但 SDK 工程化和分发需要权衡。

影响：
- API 风格、包管理、Windows 能力接入、后续工具链都会受影响。

决策：
- Phase 1 使用 Rust。
- 详见 [ADR-0005](../07_decisions/ADR-0005-implementation-language.md)。

### OQ-0002：Phase 1 Detector 范围
状态：Closed

候选：
- 颜色 + 模板。
- OCR + 颜色。
- OCR + 模板。

影响：
- Phase 1 的真实可用性和实现成本。

决策：
- Phase 1 实现 OCR Detector 和 Template Detector。
- 详见 [ADR-0006](../07_decisions/ADR-0006-phase1-detectors.md)。

### OQ-0003：Phase 1 是否支持独占全屏
状态：Closed

候选：
- 只支持窗口/无边框。
- 尝试支持独占全屏。

建议：
- Phase 1 优先窗口/无边框，独占全屏后置。

决策：
- Phase 1 不承诺支持独占全屏。
- 详见 [ADR-0008](../07_decisions/ADR-0008-phase1-fullscreen-scope.md)。

### OQ-0004：第一验证场景
状态：Open

候选：
- 真实塔防游戏入口。
- Demo 窗口或静态截图。
- 二者结合。

建议：
- 先用 Demo/静态截图验证核心接口，再用真实窗口做集成。

### OQ-0005：Trace 存储格式
状态：Closed

候选：
- JSONL + 图片文件。
- SQLite + 图片文件。
- 目录化事件文件。

建议：
- Phase 1 使用 JSONL + 图片文件，简单透明。

决策：
- Phase 1 使用 JSONL + screenshots 目录。
- 详见 [ADR-0007](../07_decisions/ADR-0007-trace-storage.md)。

### OQ-0006：配置 DSL 出现时间
状态：Closed

建议：
- Phase 4 之前不正式设计 DSL。Phase 1-3 使用代码 SDK 打磨抽象。

决策：
- 配置 DSL 后置到 Phase 4，从稳定代码 API 反推。
- 详见 [ADR-0003](../07_decisions/ADR-0003-code-sdk-first.md) 和 [未来配置 DSL 方向](../04_api/config_dsl_future.md)。

## 当前阶段
Phase 0。

## 关联文档
- [阶段计划](phase_plan.md)
- [需求澄清](../00_product/requirements.md)
