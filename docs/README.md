# AutoPlayKit 文档中心

## 目的
本文档作为 AutoPlayKit 的设计文档入口，说明文档组织方式、阅读顺序和维护约定。

## 背景
AutoPlayKit 当前处于设计阶段。项目目标是先通过标准软件工程流程澄清需求、架构、模块边界和阶段计划，再进入开发实现。

## 文档结构
```text
docs/
  00_product/          产品愿景、需求、范围、术语、路线图
  01_research/         参考项目分析和领域笔记
  02_architecture/     总体架构、模块图、运行流、数据流、扩展模型
  03_detailed_design/  各核心模块详细设计
  04_api/              SDK API、Adapter API、错误模型、Trace Schema
  05_testing/          测试策略、验收标准、场景矩阵
  06_project_plan/     阶段计划、里程碑、风险、开放问题
  07_decisions/        架构决策记录 ADR
```

## 推荐阅读顺序
1. [产品愿景](00_product/vision.md)
2. [需求澄清](00_product/requirements.md)
3. [非功能需求](00_product/non_functional_requirements.md)
4. [阶段范围](00_product/scope.md)
5. [核心术语](00_product/glossary.md)
6. [参考项目分析](01_research/reference_projects.md)
7. [总体架构](02_architecture/overview.md)
8. [详细设计目录](03_detailed_design/README.md)
9. [API 设计目录](04_api/README.md)
10. [测试策略](05_testing/test_strategy.md)
11. [阶段计划](06_project_plan/phase_plan.md)
12. [Phase 1 实现方案](06_project_plan/phase1_implementation_plan.md)
13. [技术选型汇总](06_project_plan/technology_selection.md)
14. [需求追踪矩阵](06_project_plan/requirements_traceability.md)
15. [开发就绪检查](06_project_plan/implementation_readiness.md)
16. [文档完整性审查](06_project_plan/documentation_audit.md)
17. [开放问题](06_project_plan/open_questions.md)
18. [ADR-0001 文档结构](07_decisions/ADR-0001-doc-structure.md)

## 当前阶段
Phase 0：设计阶段已完成，准备进入 Phase 1。

当前文档已覆盖需求、架构、详细设计、API、测试、实现方案、ADR、需求追踪和开发就绪检查。下一步可以进入 Phase 1 代码骨架初始化。

## 文档维护约定
- 所有需求、设计和决策优先进入文档，再进入开发。
- 长期蓝图和当前阶段能力必须明确区分。
- 设计变更需要更新相关 ADR 或开放问题。
- 详细设计文档在对应模块开始设计时再填充，避免提前产生空洞文档。

## 关联文档
- [阶段计划](06_project_plan/phase_plan.md)
- [Phase 1 实现方案](06_project_plan/phase1_implementation_plan.md)
- [技术选型汇总](06_project_plan/technology_selection.md)
- [文档完整性审查](06_project_plan/documentation_audit.md)
- [开放问题](06_project_plan/open_questions.md)
- [ADR-0001 文档结构](07_decisions/ADR-0001-doc-structure.md)
