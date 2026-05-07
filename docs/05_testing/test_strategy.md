# 测试策略

## 目的
定义 AutoPlayKit 的测试层次、测试边界、Phase 1 测试重点和长期测试演进方向。

## 测试原则
- 核心逻辑优先脱离真实游戏测试。
- Fake Provider 必须覆盖 Runtime 主流程。
- Detector 必须支持静态截图测试。
- Windows 集成测试可以是环境依赖测试，不阻塞纯单元测试。
- Trace 必须作为验收证据。

## 测试层次
### Unit Test
覆盖：
- 坐标转换。
- Pathfinding。
- Adapter 校验。
- 错误模型。
- TraceEvent 序列化。

### Detector Test
覆盖：
- 静态截图颜色识别。
- 静态截图模板识别。
- 低置信度。
- 区域越界。

### Runtime Test
覆盖：
- FakeWindowProvider。
- FileSnapshotProvider。
- FakeActionExecutor。
- SceneResolver。
- Navigator.goTo。
- TaskRunner.run。
- FileTraceSink。

### Integration Test
覆盖：
- Windows 窗口解析。
- Windows 客户区截图。
- Windows click/key/wait。

### Replay Test
Phase 1 只保证 Trace 数据足够 Replay。完整 Replay 引擎后置。

### Acceptance Test
覆盖：
- 静态 Demo 跑通识别和 Trace。
- Fake 导航跑通 goTo 和 Handover。
- TaskHandler 被触发并写 Trace。

## 测试环境
Phase 1 至少需要：
- Rust toolchain。
- OpenCV 本地依赖。
- 静态截图 fixtures。
- Windows 手动集成测试环境。

## 不测范围
Phase 1 不测试：
- 独占全屏。
- 非 Windows OCR Provider。
- 复杂 Overlay/Interruption。
- Scheduler。
- 多平台。
- AI Planner。
- 侵入式或规避类能力。

## 当前阶段
Phase 0，Phase 1 测试计划已完成。

## 关联文档
- [Phase 1 测试计划](phase1_test_plan.md)
- [验收标准](acceptance_criteria.md)
- [运行场景矩阵](scenario_matrix.md)
