# WindowContext 详细设计

## 目的
定义 AutoPlayKit 如何定位、描述和校验目标游戏窗口，并为截图、坐标转换、安全检查和 Trace 提供统一窗口上下文。

## 背景
AutoPlayKit 不能依赖固定桌面分辨率或全屏截图。为了兼容窗口模式、无边框模式、不同分辨率和 DPI，运行时必须以目标窗口和客户区作为核心基准，而不是默认整个屏幕。

## 职责
WindowContext 模块负责：
- 根据窗口标题、进程名、句柄或 Adapter 声明定位目标窗口。
- 获取窗口矩形和客户区矩形。
- 获取 DPI scale 和显示器信息。
- 判断窗口是否存在、是否最小化、是否前台。
- 推断窗口模式：windowed、borderless、fullscreen-like。
- 为 CoordinateTransformer 提供坐标基准。
- 为 PerceptionProvider 提供截图区域。
- 为 Trace 提供窗口状态记录。

## 不负责
WindowContext 不负责：
- 不执行截图。
- 不执行键鼠输入。
- 不识别游戏界面。
- 不决定 Recovery 策略。
- 不保证独占全屏一定可截图。

## 输入
```text
WindowTarget {
  title?: string
  processName?: string
  processId?: number
  handle?: string
  matchMode?: exact | contains | regex
}
```

Phase 1 建议：
- 支持 `title contains` 或显式 `handle`。
- 若匹配多个窗口，返回明确错误，不自动猜测。

## 输出
```text
WindowContext {
  id: string
  title: string
  processId?: number
  handle?: string
  windowRect: Rect<Screen>
  clientRect: Rect<Screen>
  clientSize: Size
  dpiScale: number
  monitorId?: string
  isForeground: boolean
  isMinimized: boolean
  mode: windowed | borderless | fullscreenLike | unknown
  capturedAt: Timestamp
}
```

## 核心接口
```text
WindowProvider.resolve(target) -> Result<WindowContext>
WindowProvider.refresh(context) -> Result<WindowContext>
WindowProvider.isForeground(context) -> boolean
WindowProvider.activate(context) -> Result<void>
WindowProvider.getClientRect(context) -> Rect<Screen>
```

Phase 1：
- `resolve`
- `refresh`
- `isForeground`
- `getClientRect`

`activate` 可以后置，Phase 1 默认不自动抢焦点，避免误操作。

## 数据流
```text
Application / Adapter
  -> WindowTarget
  -> WindowProvider.resolve
  -> WindowContext
  -> SafetyCheck / PerceptionProvider / CoordinateTransformer / TraceWriter
```

## 窗口模式处理
### Windowed
有窗口边框和标题栏。截图和坐标应基于客户区。

### Borderless
无边框但仍由桌面窗口管理。截图和坐标仍基于客户区。

### Fullscreen-like
覆盖显示器的无边框窗口。Phase 1 可按 borderless 处理。

### Exclusive Fullscreen
独占全屏可能无法通过普通窗口截图稳定捕获。Phase 1 不承诺支持，后续由 PerceptionProvider 技术选型决定。

## 安全策略
Phase 1 默认：
- 目标窗口不存在：失败。
- 目标窗口最小化：失败。
- 目标窗口失焦：暂停或失败。
- 不在前台时不执行 Action。

后续可扩展：
- 自动激活窗口。
- 后台截图。
- 后台输入。

## 错误处理
```text
WindowNotFound
WindowAmbiguous
WindowMinimized
WindowNotForeground
ClientRectUnavailable
DpiUnavailable
UnsupportedWindowMode
```

## 边界情况
- 多显示器，窗口在副屏。
- 显示器存在负坐标。
- 不同显示器 DPI 不一致。
- 窗口移动或缩放后旧上下文失效。
- 游戏启动器和游戏主窗口标题相似。
- 游戏崩溃弹窗成为前台窗口。

## 测试点
- 单窗口匹配成功。
- 多窗口匹配失败并给出候选。
- 窗口移动后 refresh 更新矩形。
- 客户区坐标正确。
- 窗口失焦时 SafetyCheck 阻止输入。
- 多显示器负坐标下 clientRect 正确记录。

## 当前阶段
Phase 0：详细设计初版。

Phase 1 应实现最小 WindowProvider。

## 待确认问题
- Phase 1 是否自动激活窗口。
- Phase 1 是否支持进程名匹配。
- 独占全屏是否明确标注为不支持。

## 关联文档
- [总体架构](../02_architecture/overview.md)
- [坐标系统设计](coordinate_system.md)
- [ADR-0002 Windows 优先](../07_decisions/ADR-0002-windows-first.md)
