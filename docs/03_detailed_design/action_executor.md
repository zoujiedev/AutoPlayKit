# ActionExecutor 详细设计

## 目的
定义 AutoPlayKit 如何执行点击、按键、拖拽、等待等动作，并确保动作执行前经过窗口安全检查、坐标转换和 Trace 记录。

## 背景
动作执行是自动化中最具风险的环节。如果窗口失焦、坐标转换错误或输入过快，可能误操作其他程序或导致任务失败。ActionExecutor 必须只执行标准化 ActionCommand，不直接接收裸坐标。

## 职责
ActionExecutor 负责：
- 执行标准 ActionCommand。
- 将逻辑动作映射到底层输入。
- 依赖 CoordinateTransformer 转换坐标。
- 执行动作前进行安全检查。
- 支持点击、按键、拖拽、滚轮、等待。
- 返回 ActionResult。
- 将动作写入 Trace。

## 不负责
ActionExecutor 不负责：
- 不规划路径。
- 不识别 Scene。
- 不决定任务策略。
- 不直接处理 Recovery。
- 不绕过窗口焦点检查。

## 输入
```text
ActionCommand {
  id?: string
  type: click | key | drag | scroll | wait | sequence
  target?: CoordinateSpec<Point | Rect>
  key?: string
  duration?: Duration
  preDelay?: Duration
  postDelay?: Duration
  safety?: ActionSafetyPolicy
}
```

## 输出
```text
ActionResult {
  actionId: string
  success: boolean
  startedAt: string
  endedAt: string
  executedTarget?: CoordinateSpec<Screen>
  error?: ActionError
}
```

## 核心接口
```text
ActionExecutor.execute(command, context) -> Result<ActionResult>
ActionExecutor.supports(actionType) -> boolean
```

## 动作类型
Phase 1：
- `click`
- `key`
- `wait`
- `sequence`

Phase 2+：
- `drag`
- `scroll`
- `hold`
- `doubleClick`
- `textInput`

## 安全检查
执行前必须检查：
- 目标窗口存在。
- 目标窗口未最小化。
- 目标窗口在前台。
- StopController 未触发。
- 坐标转换未越界。

Phase 1 原则：
- 目标窗口失焦时不执行动作。

## 坐标转换
对于点击类动作：
```text
ActionCommand.target
  -> CoordinateTransformer.toScreen
  -> ActionExecutor backend
```

若 target 是 Rect：
- 默认点击中心点。
- 后续可支持 Rect 内随机点或 Adapter 指定 anchor point。

## 后端
### FakeActionExecutor
用于测试。只记录动作，不真实输入。

### WindowsSoftwareActionExecutor
Phase 1 候选。通过普通系统输入模拟键鼠。

### HardwareActionExecutor
后续扩展。通过硬件输入设备执行。

### AdbActionExecutor
后续扩展。用于 Android/模拟器。

## 输入节流
ActionExecutor 应支持：
- preDelay。
- postDelay。
- 最小动作间隔。
- 长按 duration。

Phase 1：
- 简单 preDelay/postDelay。

后续：
- 输入速率限制。
- 拟人化输入策略作为可选层，不进入核心必需能力。

## 错误处理
```text
UnsupportedAction
WindowNotForeground
CoordinateConversionFailed
TargetOutOfBounds
InputBackendFailed
ActionTimeout
Stopped
```

## Trace 要求
每个动作记录：
- 原始 ActionCommand。
- 坐标转换结果。
- 安全检查结果。
- 后端类型。
- 开始和结束时间。
- 成功或失败。

## 边界情况
- 点击点落在窗口外。
- 窗口执行前移动。
- 按键被输入法拦截。
- 游戏吞输入。
- UI 动画未完成导致点击无效。
- 多显示器坐标为负数。

## Phase 1 设计取舍
应实现：
- FakeActionExecutor。
- Windows 基础键鼠动作。
- click/key/wait/sequence。
- 前台安全检查。
- 坐标转换 Trace。

暂不实现：
- 拟人化轨迹。
- 硬件输入。
- 后台输入。
- 复杂拖拽和文本输入。

## 测试点
- FakeExecutor 记录动作。
- click 坐标转换到 Screen。
- 窗口失焦时拒绝执行。
- 越界坐标返回错误。
- sequence 中任一步失败时返回结构化错误。

## 当前阶段
Phase 0：详细设计初版。

## 待确认问题
- Phase 1 Windows 输入库技术选型。
- 是否需要 doubleClick 进入 Phase 1。
- 是否将拟人化输入作为独立可选模块。

## 关联文档
- [坐标系统设计](coordinate_system.md)
- [WindowContext 设计](window_context.md)
- [Navigator 设计](navigator.md)
