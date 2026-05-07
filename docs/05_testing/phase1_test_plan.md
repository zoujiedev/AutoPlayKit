# Phase 1 测试计划

## 目的
定义 Phase 1 的具体测试范围、测试类型、测试数据、验收场景和不测范围。

## 测试目标
验证 Phase 1 最小闭环：
```text
WindowContext -> Perception -> Detector -> SceneResolver -> Navigator -> ActionExecutor -> TaskRunner -> Trace
```

## 测试类型
### Unit Test
覆盖：
- Result/Error。
- CoordinateTransformer。
- SceneGraph Pathfinder。
- Adapter Validator。
- TraceEvent serialization。

### Detector Test
覆盖：
- FakeOcrProvider 在静态 fixture 上返回预期文本。
- WindowsOcrProvider 在 Windows 环境中识别文本区域。
- OpenCvTemplateDetector 在静态截图上命中。
- TemplateDetector 模板不存在或低分。
- Anchor region 越界。

### Runtime Test
覆盖：
- FileSnapshotProvider。
- FakeWindowProvider。
- FakeActionExecutor。
- SceneResolver。
- Navigator.goTo。
- TaskRunner.run。
- FileTraceSink。

### Integration Test
覆盖：
- WindowsWindowProvider resolve。
- WindowsCaptureProvider captureClient。
- WindowsActionExecutor click/key/wait。

Integration Test 可标记为手动或环境依赖测试，不阻塞纯单元测试。

## 测试数据
建议目录：
```text
tests/fixtures/
  screenshots/
    home.png
    mode_menu.png
    tower_defense_lobby.png
  templates/
    play_button.png
    tower_defense_icon.png
```

## 关键测试场景
### TS-001：静态截图识别 Home Scene
输入：
- home.png。
- home Scene anchors。

期望：
- SceneResolver 返回 home。
- DetectionResult 包含 confidence 和 evidence。
- Trace 包含 detection_completed。

### TS-002：SceneGraph BFS
输入：
- home -> mode_menu -> tower_defense_lobby。

期望：
- Pathfinder 返回两步路径。
- 无路径时返回 PathNotFound。

### TS-003：Navigator Handover
输入：
- FakeActionExecutor。
- Fake RuntimeState 按 Transition 推进。

期望：
- goTo("tower_defense_lobby") 返回 handover。
- Trace 包含 path_planned、action_completed、handover_triggered。

### TS-004：坐标转换
输入：
- Normalized point。
- ClientRect。

期望：
- 转换为正确 Screen 坐标。
- 越界返回 ConversionOutOfBounds。

### TS-005：窗口失焦拒绝动作
输入：
- WindowContext.isForeground = false。

期望：
- ActionExecutor 返回 WindowNotForeground。
- 不执行底层输入。

### TS-006：TaskHandler 执行
输入：
- handler id。
- Fake TaskContext。

期望：
- TaskRunner 返回 success。
- Trace 包含 task_started 和 task_completed。

### TS-007：Trace JSONL
输入：
- 一次完整 Fake 导航。

期望：
- metadata.json 存在。
- events.jsonl 每行可解析。
- screenshot 引用存在或明确标记 missing。

### TS-008：OCR Detector
输入：
- FakeOcrProvider fixture。
- 文本 Anchor。

期望：
- OcrDetector 返回 matched。
- rawOutput 记录 OCR 文本。

### TS-009：OpenCV Template Detector
输入：
- screenshot fixture。
- template fixture。

期望：
- OpenCvTemplateDetector 返回 matched region。
- confidence 达到阈值。

## 不测范围
Phase 1 不测试：
- 独占全屏。
- 非 Windows OCR Provider。
- 复杂 Overlay。
- Dialogue/Choice。
- Scheduler。
- 多平台。
- AI Planner。
- 反作弊规避或侵入式能力。

## 通过标准
- Unit Test 全部通过。
- Detector Test 全部通过。
- Runtime Fake 测试全部通过。
- Integration Test 至少在开发环境手动验证一次。
- Phase 1 验收场景可生成 Trace。

## 当前阶段
Phase 0。

## 关联文档
- [测试策略](test_strategy.md)
- [验收标准](acceptance_criteria.md)
- [Phase 1 实现方案](../06_project_plan/phase1_implementation_plan.md)
