# AutoPlayKit 扩展模型

## 目的
定义 AutoPlayKit 如何在不修改 SDK 核心的情况下扩展游戏适配、识别能力、动作后端、任务模型、配置 DSL 和工具链。

## 背景
AutoPlayKit 的长期目标是通用 SDK。若扩展点设计不清晰，后续每接入一个游戏或平台都需要修改核心代码，项目会退化成脚本合集。

## 扩展点总览
```text
GameAdapter
DetectorProvider
PerceptionProvider
ActionExecutor
TaskHandler
RecoveryStrategy
TraceSink
DomainDataLoader
AuthoringTool
ConfigDslAdapter
```

## GameAdapter 扩展
GameAdapter 是最重要的扩展点。

Adapter 提供：
- scenes。
- transitions。
- task handlers。
- overlays。
- interruptions。
- detectors。
- layout profiles。
- domain data。

Adapter 不允许：
- 修改 Core Runtime 主循环。
- 绕过 CoordinateTransformer 执行裸坐标。
- 直接写平台输入。
- 将业务逻辑注入 SDK 核心。

Phase 1：
- 单 Adapter 静态注册。

后续：
- AdapterRegistry。
- 多 Adapter 管理。
- Adapter 版本声明。
- Adapter capability 声明。

## DetectorProvider 扩展
DetectorProvider 支持多种识别方式：
- 颜色锚点。
- 模板匹配。
- OCR。
- 图标检测。
- 小地图识别。
- 自定义模型。

Detector 输出统一 `DetectionResult`，使 SceneResolver 不依赖具体算法。

Phase 1：
- 实现至少两类基础 Detector。

后续：
- Provider 插件化。
- 识别结果融合。
- Detector Replay。

## PerceptionProvider 扩展
PerceptionProvider 提供画面输入。

可能来源：
- Windows 窗口截图。
- 全屏截图。
- 文件截图。
- Replay 截图。
- 模拟器截图。
- ADB 截图。

Phase 1：
- Windows 窗口/客户区截图。
- 静态截图 Provider 可用于测试。

后续：
- 多显示器。
- 独占全屏兼容。
- 模拟器和 Android。

## ActionExecutor 扩展
ActionExecutor 执行动作。

可能后端：
- Windows 软件键鼠。
- 硬件输入设备。
- ADB。
- 模拟器 API。
- 测试用 FakeExecutor。

统一输入：
- `ActionCommand`。

统一输出：
- `ActionResult`。

Phase 1：
- Windows 软件键鼠或 FakeExecutor + Windows executor。

后续：
- 多后端选择。
- 输入节流。
- 动作安全策略。

## TaskHandler 扩展
TaskHandler 负责具体业务流程。

Phase 1：
- 函数式 TaskHandler。

Phase 2：
- 状态机任务。
- precondition。
- success condition。
- fallback。

Phase 3：
- 领域策略驱动任务，如塔防波次和地图策略。

长期：
- 行为树可选。
- 更高级 Planner 可选。

## RecoveryStrategy 扩展
RecoveryStrategy 分层扩展：
- Action retry。
- Transition retry。
- Scene recovery。
- Task fallback。
- Global recovery。

Phase 1：
- 基础失败返回和 Trace。

Phase 2：
- 可配置 retry 和 fallback。

长期：
- Adapter 自定义恢复策略。

## TraceSink 扩展
TraceSink 负责保存执行事实。

可能实现：
- JSONL + 图片目录。
- SQLite。
- 本地文件 + 报告。
- 远程采集服务。

Phase 1：
- JSONL + 图片目录。

后续：
- 可视化 Trace。
- Replay。
- 失败样本收集。

## DomainDataLoader 扩展
用于加载具体游戏业务数据。

例子：
- 塔防地图。
- 策略 JSON。
- 防御塔配置。
- UI layout profile。

原则：
- DomainData 不进入 SDK 核心。
- SDK 只提供加载和版本管理机制。

Phase 3 引入。

## Config DSL 扩展
配置 DSL 后置。

路线：
```text
Phase 1-3: 代码 SDK
Phase 4: 从稳定 API 反推 DSL
```

DSL 可覆盖：
- Scene。
- Anchor。
- Transition。
- Overlay。
- Interruption。
- Task 配置。

不应过早固定 schema。

## Authoring Tools 扩展
后期工具：
- 截图区域标注。
- OCR 测试。
- 模板采集。
- SceneGraph 可视化。
- Trace 查看。
- 地图/策略编辑器。

工具链依赖稳定的 Core Runtime 和 API，不反向决定核心架构。

## 版本和兼容
长期需要：
- SDK version。
- Adapter API version。
- Domain schema version。
- Trace schema version。

Phase 1 可先记录版本字段，不做复杂兼容策略。

## 当前阶段
Phase 0：扩展模型初版。

## 待确认问题
- Phase 1 是否需要 Adapter capability 声明。
- Provider 是编译期注册还是运行时注册。
- Trace schema 版本是否从 Phase 1 开始写入。

## 关联文档
- [总体架构](overview.md)
- [模块地图](module_map.md)
- [API 设计目录](../04_api/README.md)
