# 设计评审清单

## 目的
在进入开发前，对需求、架构、详细设计、API、测试和实现方案进行统一评审，避免遗漏关键工程问题。

## 产品与范围
- [ ] 项目定位是否仍是通用游戏自动化 SDK。
- [ ] Phase 1 是否仍聚焦最小运行闭环。
- [ ] 非目标是否明确，包括 GUI、DSL、多平台、独占全屏、AI Planner。
- [ ] 长期能力是否有阶段归属。

## 架构
- [ ] Core Runtime、Provider、Game Adapter、Authoring Tools 边界是否清晰。
- [ ] Provider 是否可替换。
- [ ] Game Adapter 是否不能直接绕过 Core Runtime。
- [ ] 模块依赖方向是否清晰。
- [ ] Runtime 主循环是否覆盖 Safety、Recognition、Navigation、Task、Trace。

## 坐标与窗口
- [ ] 是否禁止裸坐标。
- [ ] CoordinateSpace 是否覆盖 Phase 1 所需场景。
- [ ] WindowContext 是否包含客户区、DPI、前台状态。
- [ ] Phase 1 全屏范围是否清楚。

## 识别与场景
- [ ] Detector 输出是否包含 confidence 和 evidence。
- [ ] SceneResolver 是否支持 all/any。
- [ ] Overlay 和 Interruption 是否已预留。
- [ ] Handler Scene 规则是否明确。

## 执行与安全
- [ ] ActionExecutor 是否在输入前检查窗口前台状态。
- [ ] ActionCommand 是否要求坐标空间。
- [ ] FakeActionExecutor 是否可用于测试。
- [ ] Phase 1 是否不包含侵入式或规避类能力。

## Trace 与错误
- [ ] Trace 是否默认启用。
- [ ] JSONL + screenshots 是否满足 Phase 1。
- [ ] 错误模型是否区分窗口、截图、识别、导航、动作、任务、业务阻塞。
- [ ] 失败时是否能定位到截图和错误。

## 测试与验收
- [ ] Unit Test 范围是否明确。
- [ ] Detector 静态截图测试是否明确。
- [ ] Fake Runtime 测试是否明确。
- [ ] Windows Integration 测试是否明确。
- [ ] Phase 1 验收标准是否可执行。

## API
- [ ] SDK API 是否能表达 Phase 1 最小闭环。
- [ ] Adapter API 是否能声明窗口、布局、Scene、Transition、Task。
- [ ] 配置 DSL 是否明确后置。
- [ ] API 是否标注 experimental。

## 开发就绪
- [ ] 关键 ADR 是否已 Accepted。
- [ ] Phase 1 实现方案是否完整。
- [ ] 开放问题是否不阻塞项目骨架初始化。
- [ ] 风险和缓解是否记录。

## 当前阶段
Phase 0。

## 关联文档
- [文档完整性审查](documentation_audit.md)
- [开发就绪检查](implementation_readiness.md)
