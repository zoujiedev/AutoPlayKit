# Game Adapter 详细设计

## 目的
定义具体游戏如何接入 AutoPlayKit，以及哪些能力属于 Adapter，哪些能力必须留在 SDK 核心。

## 背景
AutoPlayKit 的核心目标是通用 SDK。为了避免 SDK 退化成单游戏脚本，具体游戏的界面、按钮、任务、弹窗、领域数据和业务策略必须通过 Game Adapter 接入。

## 职责
Game Adapter 负责：
- 声明游戏标识和版本。
- 声明目标窗口匹配规则。
- 声明 LayoutProfile。
- 定义 Scene、Anchor、Transition。
- 定义 Overlay 和 Interruption。
- 注册 TaskHandler。
- 加载领域数据。
- 提供 Adapter 自定义 Detector 参数。
- 提供 Adapter 自定义 RecoveryStrategy。

## 不负责
Game Adapter 不负责：
- 不实现 Core Runtime 主循环。
- 不直接访问平台截图 API。
- 不直接执行底层键鼠输入。
- 不绕过 CoordinateTransformer。
- 不修改 SDK 核心路径规划算法。
- 不提供侵入式或规避类能力。

## Adapter 结构草案
```text
GameAdapter {
  id: string
  name: string
  version: string
  sdkVersion: string
  windowTarget: WindowTarget
  layoutProfiles: LayoutProfile[]
  scenes: Scene[]
  overlays?: Overlay[]
  interruptions?: Interruption[]
  tasks: TaskHandlerRegistration[]
  domainData?: DomainDataRegistration[]
}
```

## Phase 1 最小 Adapter
Phase 1 只需要：
```text
id
name
windowTarget
layoutProfile
scenes
transitions
taskHandlers
```

目标：
- 定义 5 到 8 个 Scene。
- 能从当前游戏界面导航到塔防入口或准备界面。
- 到达 handler Scene 后触发 TaskHandler。

## Scene 定义
Adapter 应定义：
- Scene id。
- 识别 Anchor。
- 匹配策略。
- 可用 Transition。
- 可选 handler。

示意：
```text
scene("home")
  .detectBy(textAnchor(...))
  .transition("mode_menu", click(...))

scene("tower_defense_lobby")
  .handler("tower_defense")
```

## TaskHandler 注册
```text
TaskHandlerRegistration {
  id: string
  sceneId: string
  handler: TaskHandler
}
```

Phase 1 TaskHandler 可以非常简单：
- 接收 TaskContext。
- 执行一个动作或输出成功。
- 返回 TaskResult。

## 领域数据
Phase 3 引入。

例子：
- 塔防地图。
- 塔防策略。
- 防御塔配置。
- 波次计划。

原则：
- 领域数据由 Adapter 加载。
- SDK 核心只提供加载机制和版本记录。
- SDK 不理解具体业务字段含义。

## Adapter 与配置 DSL
Phase 1-3 使用代码 SDK。

Phase 4 可将稳定 Adapter 定义映射到配置 DSL：
- scenes。
- anchors。
- transitions。
- overlays。
- interruptions。

不在 Phase 1 固化 schema。

## Adapter 生命周期
```text
register adapter
  -> validate adapter
  -> resolve window target
  -> load layout profile
  -> build scene graph
  -> start runtime
```

验证内容：
- Scene id 唯一。
- Transition target 存在。
- Handler id 存在。
- Anchor 坐标空间有效。
- LayoutProfile 存在。

## 错误处理
```text
AdapterInvalid
SceneDuplicate
TransitionTargetMissing
HandlerMissing
LayoutProfileMissing
DomainDataLoadFailed
UnsupportedSdkVersion
```

## 边界情况
- 游戏更新后 UI 改动。
- 多个版本 UI 同时存在。
- 活动入口导致 SceneGraph 变化。
- 同一个游戏不同分辨率布局不同。
- Adapter 需要多个 LayoutProfile。
- Handler Scene 无 Anchor。

## 测试点
- Adapter 注册成功。
- 重复 Scene id 报错。
- Transition target 不存在时报错。
- Handler 缺失时报错。
- Anchor 坐标空间缺失时报错。
- 使用 FakeRuntime 验证 handler 接管。

## 当前阶段
Phase 0：详细设计初版。

Phase 1 应实现最小 Adapter 注册和校验。

## 待确认问题
- Adapter 是否支持多 LayoutProfile。
- Adapter 是否需要 capability 声明。
- Phase 1 是否要求 Adapter 版本字段。

## 关联文档
- [Scene System 设计](scene_system.md)
- [Navigator 设计](navigator.md)
- [扩展模型](../02_architecture/extension_model.md)
