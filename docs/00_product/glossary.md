# AutoPlayKit 核心术语

## 目的
统一项目中的关键术语，避免后续设计和开发中概念混用。

## 术语

### Core Runtime
SDK 核心运行时。负责生命周期、上下文、任务运行、导航、恢复、Trace 和插件协作。

### Game Adapter
某个游戏的适配包。提供该游戏的 Scene、Detector、Transition、TaskHandler、Overlay、Interruption 和领域数据。

### Perception
感知层。负责获取截图、窗口画面、OCR 输入、图像区域等原始信息。

### Detector
识别器。根据截图、OCR、模板或颜色等信息判断某个目标是否存在。

### Anchor
用于判断 Scene 或 Overlay 的识别锚点，如文本区域、颜色点、模板图、图标区域。

### BaseScene
主流程界面，如大厅、玩法选择、塔防准备、战斗中、结算页。

### Overlay
叠加在 BaseScene 之上的弹窗或浮层，如奖励弹窗、确认框、活动广告、网络提示。

### Interruption
打断主流程但不一定是错误的状态，如加载动画、剧情、对话、匹配等待、教程引导。

### SceneGraph
场景图。由 Scene 和 Transition 组成，描述从一个界面可以通过哪些动作跳转到哪些界面。

### Transition
场景跳转边。包含来源 Scene、目标 Scene、执行动作、预期结果、等待和重试策略。

### Navigator
导航器。根据当前 Scene 和目标 Scene，在 SceneGraph 中规划路径并执行跳转。

### Action
一个可执行动作，如点击、按键、拖拽、等待、组合动作。

### ActionExecutor
动作执行器。负责把逻辑动作转换为真实输入，如 Windows 键鼠输入、硬件输入或 ADB 输入。

### TaskHandler
任务处理器。到达目标 Scene 后接管控制权，执行具体业务任务。

### Recovery
恢复系统。处理识别失败、跳转失败、未知界面、窗口失焦、卡住等异常。

### BlockedReason
业务阻塞原因，如体力不足、次数已用完、等级不足、背包满。这不是系统错误，而是任务条件不满足。

### Trace
执行过程记录。包括截图、识别证据、动作、预期结果、实际结果、错误和恢复过程。

### Replay
基于 Trace 或历史截图离线重放 Detector、Navigator 或 Task 判断。

### WindowContext
目标窗口上下文。包括窗口句柄、标题、窗口矩形、客户区、DPI、显示器和窗口模式。

### CoordinateSpace
坐标空间。包括屏幕坐标、窗口坐标、客户区坐标、归一化坐标、游戏地图坐标、网格坐标。

### CoordinateTransformer
坐标转换器。负责在不同 CoordinateSpace 之间转换坐标。

### LayoutProfile
布局配置。描述 Adapter 的设计基准分辨率、缩放策略和 UI 校准方式。

### CalibrationAnchor
校准锚点。用于推导当前 UI 缩放、偏移或布局变体。

## 当前阶段
Phase 0。

## 关联文档
- [需求澄清](requirements.md)
- [阶段计划](../06_project_plan/phase_plan.md)
