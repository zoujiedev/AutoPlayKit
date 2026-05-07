# Coordinate System 详细设计

## 目的
定义 AutoPlayKit 的坐标空间、坐标声明、转换规则和布局适配原则，避免 SDK 依赖固定分辨率或裸屏幕坐标。

## 背景
通用自动化最常见的失败原因之一是强绑定绝对坐标。AutoPlayKit 要兼容窗口模式、无边框、不同游戏分辨率、不同 DPI 和后续地图/网格坐标，必须从核心 API 层要求所有坐标声明坐标空间。

## 职责
Coordinate System 负责：
- 定义坐标空间。
- 表达点、矩形、尺寸。
- 执行坐标转换。
- 支持设计基准分辨率和运行时窗口尺寸之间的映射。
- 支持 Adapter 声明 LayoutProfile。
- 支持后续 CalibrationAnchor 校准。
- 将转换过程写入 Trace。

## 不负责
Coordinate System 不负责：
- 不定位窗口。
- 不截图。
- 不判断 UI 是否存在。
- 不做地图寻路。
- 不决定点击是否安全。

## 坐标空间
### Screen
桌面全局坐标。最终键鼠输入通常需要 Screen 坐标。

### Window
以窗口外框左上角为原点。

### Client
以游戏客户区左上角为原点。UI 自动化应优先使用 Client。

### Normalized
相对客户区的 0.0 到 1.0 坐标。适合适配不同分辨率的 UI。

### Design
以 Adapter 声明的设计基准分辨率为原点和尺寸，如 1920x1080。该空间用于迁移传统绝对坐标，但必须经过转换。

### Game
游戏内部地图或世界坐标。由 Adapter 定义语义。

### Grid
网格坐标，如塔防地图格子。由领域数据定义。

## 核心数据结构
```text
Point {
  x: number
  y: number
  space: CoordinateSpace
}

Rect {
  x: number
  y: number
  width: number
  height: number
  space: CoordinateSpace
}

CoordinateSpec {
  kind: point | rect
  value: Point | Rect
  layoutProfile?: string
}
```

## LayoutProfile
```text
LayoutProfile {
  id: string
  baseWidth: number
  baseHeight: number
  scaleMode: fitClient | stretch | fixedAspect | calibrated
  safeArea?: Rect<Normalized>
  calibrationAnchors?: CalibrationAnchor[]
}
```

Phase 1：
- 支持 `Design -> Client -> Screen`。
- 支持 `Normalized -> Client -> Screen`。

Phase 3：
- 支持 `calibrated`。
- 支持 `Game/Grid -> Client -> Screen`。

## 转换规则
常见转换：
```text
Client -> Screen:
  screen.x = window.clientRect.x + client.x
  screen.y = window.clientRect.y + client.y

Normalized -> Client:
  client.x = normalized.x * clientWidth
  client.y = normalized.y * clientHeight

Design -> Client:
  client.x = design.x * clientWidth / baseWidth
  client.y = design.y * clientHeight / baseHeight
```

注意：
- `Design -> Client` 不是万能方案。不同长宽比、UI 缩放和布局变体需要 LayoutProfile 或 CalibrationAnchor。
- 对于点击区域，建议用 Rect 中心点或 Adapter 显式指定点击点。

## 核心接口
```text
CoordinateTransformer.toScreen(spec, windowContext, layoutProfile?) -> CoordinateSpec<Screen>
CoordinateTransformer.toClient(spec, windowContext, layoutProfile?) -> CoordinateSpec<Client>
CoordinateTransformer.convert(spec, targetSpace, context) -> CoordinateSpec
```

## 数据流
```text
Adapter defines Anchor/Action coordinates
  -> CoordinateSpec
  -> Runtime resolves WindowContext
  -> CoordinateTransformer converts to Client/Screen
  -> PerceptionProvider or ActionExecutor consumes converted coordinates
  -> Trace records source and converted coordinates
```

## 错误处理
```text
UnsupportedCoordinateSpace
MissingWindowContext
MissingLayoutProfile
InvalidCoordinateValue
ConversionOutOfBounds
AspectRatioMismatch
CalibrationUnavailable
```

## 边界情况
- 21:9 或 16:10 分辨率，UI 不按简单比例缩放。
- 游戏内 UI 缩放设置改变。
- 窗口客户区尺寸不是设计比例。
- DPI 缩放导致物理像素和逻辑像素差异。
- 坐标转换后落在客户区外。
- 多显示器负坐标。

## 测试点
- Normalized 坐标在不同窗口尺寸下转换正确。
- Design 坐标在 1920x1080 和其他尺寸下按比例转换。
- Client 坐标转 Screen 时正确叠加 clientRect。
- 转换越界能返回明确错误。
- Trace 记录转换前后坐标。

## 当前阶段
Phase 0：详细设计初版。

Phase 1 应实现 `Screen`、`Client`、`Normalized`、`Design` 的基础转换。

## 待确认问题
- Phase 1 是否引入 `Design` 坐标空间，还是只使用 Client/Normalized。
- 是否要求所有 Adapter 必须声明 LayoutProfile。
- DPI 处理采用物理像素还是逻辑像素作为内部标准。

## 关联文档
- [WindowContext 设计](window_context.md)
- [ADR-0004 坐标空间强制声明](../07_decisions/ADR-0004-coordinate-space-required.md)
- [数据流](../02_architecture/data_flow.md)
