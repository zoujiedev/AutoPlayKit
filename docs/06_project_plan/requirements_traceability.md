# 需求追踪矩阵

## 目的
将需求澄清中的关键需求追踪到设计文档、API 文档、实现方案和验收标准，确保开发前没有需求悬空。

## 追踪矩阵
| ID | 需求 | 阶段 | 设计/方案文档 | 验收位置 | 状态 |
| --- | --- | --- | --- | --- | --- |
| R-001 | 通用游戏自动化 SDK，不做单游戏脚本 | Phase 0+ | vision.md, overview.md, game_adapter.md | acceptance_criteria.md | Covered |
| R-002 | Windows PC 优先 | Phase 1 | ADR-0002, phase1_implementation_plan.md | phase1_test_plan.md | Covered |
| R-003 | 代码 SDK 优先，DSL 后置 | Phase 1 | ADR-0003, sdk_api_draft.md, config_dsl_future.md | implementation_readiness.md | Covered |
| R-004 | SDK 核心和 Game Adapter 分离 | Phase 1 | game_adapter.md, adapter_api.md, module_map.md | phase1_test_plan.md | Covered |
| R-005 | 不依赖固定 1080p 或固定分辨率 | Phase 1+ | coordinate_system.md, ADR-0004 | phase1_test_plan.md | Covered |
| R-006 | 支持窗口/无边框/fullscreen-like，独占全屏后置 | Phase 1 | window_context.md, ADR-0008 | acceptance_criteria.md | Covered |
| R-007 | 所有坐标必须声明 CoordinateSpace | Phase 1 | coordinate_system.md, sdk_api_draft.md | phase1_test_plan.md | Covered |
| R-008 | 支持 WindowContext | Phase 1 | window_context.md | phase1_test_plan.md | Covered |
| R-009 | 支持 Perception Snapshot | Phase 1 | perception.md, data_flow.md | phase1_test_plan.md | Covered |
| R-010 | 支持 OCR 和 Template Detector | Phase 1 | perception.md, ADR-0006 | phase1_test_plan.md | Covered |
| R-011 | 支持 Scene、Anchor、Transition、SceneGraph | Phase 1 | scene_system.md, adapter_api.md | phase1_test_plan.md | Covered |
| R-012 | 支持 Navigator.goTo 和 BFS | Phase 1 | navigator.md, phase1_implementation_plan.md | phase1_test_plan.md | Covered |
| R-013 | 支持 TaskHandler Handover | Phase 1 | task_runner.md, navigator.md | phase1_test_plan.md | Covered |
| R-014 | Trace 是核心能力 | Phase 1 | trace_replay.md, trace_schema.md, ADR-0007 | phase1_test_plan.md | Covered |
| R-015 | Overlay 和 Interruption 作为一等概念 | Phase 2+ | interruption_overlay.md, scene_system.md | scenario_matrix.md | Covered |
| R-016 | Recovery 分层 | Phase 2+ | recovery.md | scenario_matrix.md | Covered |
| R-017 | BlockedReason 区分业务阻塞 | Phase 2+ | task_runner.md, error_model.md | scenario_matrix.md | Covered |
| R-018 | Scheduler 后置 | Phase 2/5 | scheduler.md | phase_plan.md | Covered |
| R-019 | 不提供侵入式或规避类能力 | Phase 0+ | requirements.md, non_functional_requirements.md | design_review_checklist.md | Covered |
| R-020 | Authoring Tools 后置 | Phase 4 | extension_model.md, roadmap.md | phase_plan.md | Covered |

## 状态定义
- Covered：已有设计和验收位置。
- Partial：已有设计但验收或实现计划不足。
- Open：需求尚未落到设计文档。

## 当前结论
Phase 1 关键需求均已有设计和验收位置。Phase 2+ 能力已在架构和详细设计中预留，但不进入 Phase 1 实现范围。

## 当前阶段
Phase 0。

## 关联文档
- [需求澄清](../00_product/requirements.md)
- [Phase 1 实现方案](phase1_implementation_plan.md)
- [验收标准](../05_testing/acceptance_criteria.md)
