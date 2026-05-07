# AutoPlayKit 里程碑

## 目的
为后续开发阶段提供里程碑规划，明确设计完成、开发启动和 Phase 1 最小闭环的检查点。

## M0：设计文档体系建立
阶段：Phase 0

完成标准：
- `docs/` 目录结构建立。
- 产品、需求、范围、术语、阶段计划、开放问题和 ADR 初版完成。

## M1：架构设计完成
阶段：Phase 0

完成标准：
- 总体架构、模块图、运行流、数据流和扩展模型完成。

## M2：核心模块详细设计完成
阶段：Phase 0

完成标准：
- Perception、WindowContext、CoordinateSystem、SceneSystem、Navigator、ActionExecutor、TaskRunner、Trace、Recovery、Adapter 的详细设计完成。

## M3：Phase 1 开发启动
阶段：Phase 1

完成标准：
- API Draft、测试策略和验收标准已评审。
- Phase 1 实现方案已完成。
- 关键 ADR 已关闭。

## M4：Phase 1 最小闭环完成
阶段：Phase 1

完成标准：
- 静态截图 Demo 跑通 Detector、SceneResolver 和 Trace。
- FakeActionExecutor 跑通 Navigator.goTo 和 Handover。
- TaskRunner 可执行函数式 TaskHandler。
- Windows Provider 完成基础窗口截图和前台输入验证。

## 当前阶段
Phase 0。

## 关联文档
- [阶段计划](phase_plan.md)
