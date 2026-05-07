# Perception 详细设计

## 目的
定义 AutoPlayKit 如何获取目标游戏窗口的画面输入，并将截图、区域、窗口上下文和坐标空间统一封装为可供 Detector 使用的感知快照。

## 背景
Perception 是识别和导航的输入来源。为了兼容窗口模式、无边框、不同分辨率和后续 Replay，Perception 不能只提供“截全屏”能力，而应以 WindowContext 和 CoordinateSpec 为基础获取窗口或区域画面。

## 职责
Perception 模块负责：
- 根据 WindowContext 捕获目标窗口或客户区截图。
- 根据 CoordinateSpec 捕获局部区域。
- 生成 PerceptionSnapshot。
- 保存或返回截图引用。
- 为 Detector 提供像素数据或图片引用。
- 为 Trace 提供截图事件。
- 支持测试和 Replay 场景的静态截图输入。

## 不负责
Perception 不负责：
- 不定位窗口。
- 不识别 Scene。
- 不执行 OCR 或模板匹配逻辑。
- 不执行坐标规划。
- 不操作键鼠。

## 输入
```text
CaptureRequest {
  window: WindowContext
  region?: CoordinateSpec<Rect>
  purpose?: recognition | verification | trace | replay
}
```

## 输出
```text
PerceptionSnapshot {
  id: string
  timestamp: string
  window: WindowContextSummary
  region: CoordinateSpec<Rect>
  imageSize: Size
  imageRef?: string
  imageData?: ImageBuffer
  source: window | screen | file | replay
}
```

## 核心接口
```text
PerceptionProvider.capture(request) -> Result<PerceptionSnapshot>
PerceptionProvider.captureClient(window) -> Result<PerceptionSnapshot>
PerceptionProvider.captureRegion(window, region) -> Result<PerceptionSnapshot>
```

Phase 1：
- `captureClient`
- `captureRegion`
- 静态文件 Provider 用于测试

## Provider 类型
### WindowCaptureProvider
捕获目标窗口客户区。Phase 1 优先。

### ScreenCaptureProvider
捕获整个屏幕或屏幕区域。可作为 fallback，但不应成为默认设计。

### FileSnapshotProvider
从本地图片加载，用于 Detector 单元测试和 Replay。

### ReplaySnapshotProvider
后续从 Trace 读取历史截图。

## 坐标处理
Perception 接收的 region 必须带 CoordinateSpace。

流程：
```text
CoordinateSpec
  -> CoordinateTransformer.toClient / toScreen
  -> PerceptionProvider capture
  -> PerceptionSnapshot records original and actual region
```

## 截图粒度
Phase 1 建议：
- Scene 识别默认截客户区。
- Anchor 检测可截局部区域。
- 失败时保存完整客户区截图。

后续可优化：
- 根据 Anchor 区域做批量裁剪。
- 缓存同一帧截图，多个 Detector 复用。
- 控制截图频率。

## 错误处理
```text
CaptureFailed
WindowUnavailable
RegionOutOfBounds
UnsupportedCaptureMode
ImageDecodeFailed
ImageSaveFailed
```

## Trace 要求
每次关键截图应记录：
- snapshot id。
- 截图来源。
- 窗口摘要。
- 原始 region。
- 实际捕获 region。
- imageRef。
- 失败原因。

## 边界情况
- 窗口被遮挡。
- 窗口最小化。
- 独占全屏。
- DPI 缩放导致捕获区域偏移。
- 多显示器负坐标。
- 截图 API 返回透明、黑屏或旧帧。
- 截图频率过高影响性能。

## Phase 1 设计取舍
应实现：
- Windows 客户区截图。
- 局部区域截图。
- 静态文件截图 Provider。
- Trace 截图保存。

暂不实现：
- 独占全屏强兼容。
- 后台窗口稳定截图。
- GPU 帧捕获。
- 高性能帧缓存系统。

## 测试点
- 客户区截图尺寸与 WindowContext 一致。
- 局部区域截图坐标正确。
- 越界区域返回明确错误。
- 静态文件 Provider 可驱动 Detector 测试。
- 截图事件写入 Trace。

## 当前阶段
Phase 0：详细设计初版。

## 待确认问题
- Phase 1 Windows 截图库技术选型。
- 是否默认每次识别保存截图。
- 是否优先裁剪 Anchor 区域还是先截完整客户区再裁剪。

## 关联文档
- [WindowContext 设计](window_context.md)
- [坐标系统设计](coordinate_system.md)
- [Trace/Replay 设计](trace_replay.md)
