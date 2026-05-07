# Phase 1 实现方案

## 目的
将需求、架构、详细设计和 API 草案收敛为 Phase 1 的可执行开发方案，明确 Rust 技术栈、模块范围、workspace 结构、开发顺序、测试策略和验收标准。

## 背景
Phase 1 的目标不是完整自动打一局游戏，而是验证 AutoPlayKit 的最小运行闭环：

```text
WindowContext -> Perception -> Detector -> SceneResolver -> Navigator -> ActionExecutor -> TaskRunner -> Trace
```

Phase 1 应优先证明“场景导航 + 任务接管 + Trace”这套抽象可落地。

## 已确认技术选型
### 实现语言
Phase 1 使用 Rust。

关联决策：
- [ADR-0005](../07_decisions/ADR-0005-implementation-language.md)

### 项目结构
Phase 1 使用 Cargo workspace 多 crate。

关联决策：
- [ADR-0009](../07_decisions/ADR-0009-rust-workspace-structure.md)

### Rust 工程栈
Phase 1 使用主流 Rust 工程栈：

- 同步 API 优先。
- 错误处理：`thiserror` + 模块化 Error enum。
- 序列化：`serde` + `serde_json`。
- 测试：Rust built-in test + `rstest` + `tempfile`。
- 日志：`tracing` + `tracing-subscriber`。
- CLI：`clap`。

关联决策：
- [ADR-0010](../07_decisions/ADR-0010-rust-mainstream-stack.md)

### Detector 范围
Phase 1 实现：
- OCR Detector。
- Template Detector。

OCR 使用 Windows OCR Provider。Template Matching 使用 OpenCV Rust 绑定。

关联决策：
- [ADR-0006](../07_decisions/ADR-0006-phase1-detectors.md)

### Windows 能力
Phase 1 使用：
- `windows` crate 接入 Win32 / Windows Graphics Capture。
- Windows OCR Provider。
- Win32 `SendInput`。

### Trace 存储
Phase 1 使用：

```text
JSONL + screenshots 目录
```

结构：

```text
traces/
  run-YYYYMMDD-HHMMSS-<runId>/
    metadata.json
    events.jsonl
    screenshots/
```

关联决策：
- [ADR-0007](../07_decisions/ADR-0007-trace-storage.md)

### 全屏支持范围
Phase 1 支持：
- 窗口模式。
- 无边框窗口模式。
- fullscreen-like 无边框窗口。

Phase 1 不承诺支持：
- 独占全屏。

关联决策：
- [ADR-0008](../07_decisions/ADR-0008-phase1-fullscreen-scope.md)

## Phase 1 Workspace 结构
建议项目结构：

```text
Cargo.toml

crates/
  autoplaykit-core/
    Cargo.toml
    src/
      lib.rs
      result.rs
      error.rs
      coordinates/
      scene/
      navigation/
      tasks/
      trace/
      adapter/

  autoplaykit-windows/
    Cargo.toml
    src/
      lib.rs
      window_provider.rs
      capture_provider.rs
      ocr_provider.rs
      action_executor.rs

  autoplaykit-vision-opencv/
    Cargo.toml
    src/
      lib.rs
      template_detector.rs

  autoplaykit-cli/
    Cargo.toml
    src/
      main.rs

examples/
  static_demo/
  tower_defense_demo/

tests/
  fixtures/
    screenshots/
    templates/
```

依赖方向：

```text
autoplaykit-core
  无 Windows / OpenCV 依赖

autoplaykit-windows
  depends on autoplaykit-core + windows

autoplaykit-vision-opencv
  depends on autoplaykit-core + opencv

autoplaykit-cli
  depends on core + windows + vision-opencv
```

## Phase 1 模块范围
### 必须实现
- Cargo workspace。
- `autoplaykit-core` 基础类型和公共 trait。
- WindowProvider trait。
- PerceptionProvider trait。
- OcrProvider trait。
- Detector trait。
- TemplateDetector trait/实现。
- ActionExecutor trait。
- CoordinateSpace：Screen、Client、Normalized、Design。
- CoordinateTransformer 基础转换。
- Scene、Anchor、Transition、SceneGraph。
- SceneResolver 的 all/any 匹配。
- BFS Pathfinder。
- Navigator.goTo。
- TaskRunner 和函数式 TaskHandler。
- FileTraceSink。
- Adapter 校验。
- FakeWindowProvider / FileSnapshotProvider / FakeActionExecutor。
- WindowsWindowProvider。
- WindowsCaptureProvider。
- WindowsOcrProvider。
- WindowsActionExecutor。
- OpenCvTemplateDetector。
- CLI 最小命令。

### 预留但不完整实现
- Overlay。
- Interruption。
- RecoveryStrategy。
- Replay。
- Scheduler。

### 明确不实现
- 配置 DSL。
- GUI 工具。
- 多平台。
- 独占全屏兼容。
- 复杂 3D 导航。
- AI Planner。
- 反作弊规避、进程注入、内存读取。

## 开发顺序
### Step 1：Workspace 骨架
- 创建 Cargo workspace。
- 创建 `autoplaykit-core`、`autoplaykit-windows`、`autoplaykit-vision-opencv`、`autoplaykit-cli`。
- 配置基础依赖和测试。

验收：
- `cargo test --workspace` 可运行。
- CLI crate 可编译空入口。

### Step 2：基础类型和错误
- 定义 `Result<T>`。
- 定义模块化 Error enum。
- 引入 `thiserror`。
- 定义基础 ID、Rect、Point、Size、Duration 类型。

验收：
- 错误类型可匹配。
- 基础类型可序列化。

### Step 3：Trace
- 实现 TraceEvent。
- 实现 FileTraceSink。
- 写入 metadata.json。
- 写入 events.jsonl。
- 支持 screenshot 引用。

验收：
- JSONL 每行可解析。
- Trace 目录结构符合 trace_schema.md。

### Step 4：坐标系统
- 实现 CoordinateSpace。
- 实现 CoordinateSpec。
- 实现 Client、Screen、Normalized、Design 转换。
- 记录转换错误。

验收：
- 不同 client size 下转换正确。
- 越界返回结构化错误。

### Step 5：Core Provider trait
- 定义 WindowProvider。
- 定义 PerceptionProvider。
- 定义 OcrProvider。
- 定义 ActionExecutor。
- 定义 Detector。
- 实现 FakeWindowProvider、FileSnapshotProvider、FakeActionExecutor。

验收：
- core 不依赖 Windows/OpenCV。
- Fake Provider 可跑单元测试。

### Step 6：Scene System
- 定义 Scene、Anchor、Transition。
- 实现 SceneGraph。
- 实现 SceneResolver all/any。
- 实现 Adapter 校验。

验收：
- 重复 Scene id 报错。
- Transition target 缺失报错。
- SceneResolver 可从 fixture 输出 RuntimeState。

### Step 7：Navigator
- 实现 BFS Pathfinder。
- 实现 Navigator.goTo。
- 接入 FakeActionExecutor。
- 支持 Handover。

验收：
- 无路径返回 PathNotFound。
- handler Scene 返回 Handover。
- 导航过程写 Trace。

### Step 8：TaskRunner
- 实现函数式 TaskHandler。
- 实现 TaskContext。
- 实现 TaskResult。

验收：
- Handover 后可执行 handler。
- handler 成功/失败写 Trace。

### Step 9：OCR Detector
- 实现 OcrProvider trait。
- 实现 FakeOcrProvider。
- 在 `autoplaykit-windows` 中实现 WindowsOcrProvider。
- 实现 OcrDetector。

验收：
- FakeOcrProvider 可测试 Scene 文本 Anchor。
- WindowsOcrProvider 可在 Windows 环境手动验证。

### Step 10：Template Detector
- 在 `autoplaykit-vision-opencv` 中实现 OpenCvTemplateDetector。
- 支持固定尺寸模板匹配。
- 输出 confidence 和 matched region。

验收：
- 静态截图 fixture 可匹配模板。
- 低分匹配返回未命中。

### Step 11：Windows Provider
- 实现 WindowsWindowProvider。
- 实现 WindowsCaptureProvider。
- 实现 WindowsActionExecutor，基于 SendInput。

验收：
- 可解析前台窗口。
- 可捕获客户区截图。
- 可执行 click/key/wait。
- 窗口失焦时拒绝输入。

### Step 12：CLI 和 Demo
- `autoplaykit-cli inspect-window`
- `autoplaykit-cli capture-window`
- `autoplaykit-cli run-static-demo`
- `autoplaykit-cli run-demo`

验收：
- 静态 Demo 跑通 Detector、SceneResolver、Trace。
- Fake 导航跑通 goTo + Handover。

## 测试策略
### Unit Tests
- 坐标转换。
- SceneGraph pathfinder。
- Adapter 校验。
- ErrorModel。
- Trace JSONL。

### Detector Tests
- Fake OCR 识别。
- Windows OCR 手动集成测试。
- OpenCV 模板识别。
- 区域越界和低置信度。

### Runtime Tests
- FakeWindowProvider。
- FileSnapshotProvider。
- FakeActionExecutor。
- Navigator.goTo。
- TaskRunner.run。

### Integration Tests
- Windows 窗口识别。
- Windows 客户区截图。
- Windows OCR。
- Windows click/key。
- OpenCV 动态链接/加载验证。

## Phase 1 验收标准
Phase 1 完成时必须满足：
- 可以注册一个 GameAdapter。
- 可以解析目标窗口上下文。
- 可以基于静态截图和 Fake OCR 识别 Scene。
- 可以基于 OpenCV 模板识别 Scene Anchor。
- 可以基于 SceneGraph 规划路径。
- 可以通过 FakeActionExecutor 跑通完整导航。
- 可以在 handler Scene 触发 TaskHandler。
- 可以生成 Trace 目录、metadata、events.jsonl 和截图引用。
- 可以在 Windows 前台窗口执行基础 click/key。
- 可以在 Windows 环境手动验证 Windows OCR。
- 失败时有结构化错误和 Trace。

## 风险与缓解
- OpenCV 构建复杂：将其隔离在 `autoplaykit-vision-opencv` crate，core 不依赖 OpenCV。
- Windows OCR 调用复杂：通过 OcrProvider trait 隔离，测试使用 FakeOcrProvider。
- Windows Capture 技术风险：先用 FileSnapshotProvider 完成核心闭环。
- SendInput 可能被游戏吞输入：Phase 1 只承诺普通前台输入，硬件输入后置。
- API 过早固化：Phase 1 API 标注 experimental。
- Trace 文件增长：Phase 1 先简单实现，后续增加策略。

## 当前阶段
Phase 0：实现方案设计完成。

## 非阻塞开放问题
- 第一阶段真实 demo 窗口选择。
- OpenCV 在本机的安装方式和 CI 策略。

## 关联文档
- [阶段计划](phase_plan.md)
- [SDK API 草案](../04_api/sdk_api_draft.md)
- [错误模型](../04_api/error_model.md)
- [Trace Schema](../04_api/trace_schema.md)
