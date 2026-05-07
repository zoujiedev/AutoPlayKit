# Adapter API 草案

## 目的
定义 Game Adapter 如何声明游戏窗口、布局、场景、跳转、任务和领域数据。

## 背景
Adapter 是 AutoPlayKit 通用性的关键。SDK 核心不包含游戏业务逻辑，具体游戏通过 Adapter 接入。

## Adapter 定义
```text
defineGame({
  id: string
  name: string
  version: string
  sdkVersion?: string
  windowTarget: WindowTarget
  layoutProfiles: LayoutProfile[]
  scenes: Scene[]
  overlays?: Overlay[]
  interruptions?: Interruption[]
  tasks: TaskHandlerRegistration[]
  domainData?: DomainDataRegistration[]
}) -> GameAdapter
```

## WindowTarget
```text
WindowTarget {
  title?: string
  processName?: string
  processId?: number
  handle?: string
  matchMode?: exact | contains | regex
}
```

Phase 1 推荐：
- title contains。

## LayoutProfile
```text
LayoutProfile {
  id: string
  baseWidth: number
  baseHeight: number
  scaleMode: fitClient | stretch | fixedAspect | calibrated
  safeArea?: CoordinateSpec<Rect>
}
```

Phase 1：
- `fitClient`。

## Scene
```text
Scene {
  id: string
  name?: string
  anchors: Anchor[]
  matchPolicy?: all | any
  transitions?: Transition[]
  handler?: string
}
```

## Anchor
```text
Anchor {
  id: string
  type: text | color | template | custom
  region?: CoordinateSpec<Rect>
  params: object
  minConfidence?: number
}
```

## Transition
```text
Transition {
  id: string
  to: string | string[]
  action: ActionCommand
  postDelay?: Duration
  timeout?: Duration
}
```

## TaskHandlerRegistration
```text
TaskHandlerRegistration {
  id: string
  sceneId: string
  handler: TaskHandler
}
```

## Overlay
```text
Overlay {
  id: string
  priority: number
  anchors: Anchor[]
  handler: OverlayHandler
}
```

Phase 1 可选。

## Interruption
```text
Interruption {
  id: string
  type: loading | cutscene | dialogue | choice | wait | custom
  priority: number
  anchors: Anchor[]
  handler: InterruptionHandler
  timeout?: Duration
}
```

Phase 1 只预留。

## Adapter 校验
注册时必须校验：
- id 非空。
- Scene id 唯一。
- Transition target 存在。
- handler 引用存在。
- Anchor 坐标空间有效。
- LayoutProfile 存在。
- windowTarget 可解析。

## Phase 1 最小 Adapter 示例
```text
defineGame({
  id: "example_td",
  name: "Example Tower Defense",
  version: "0.1.0",
  windowTarget: { title: "Example Game", matchMode: "contains" },
  layoutProfiles: [{ id: "default", baseWidth: 1920, baseHeight: 1080, scaleMode: "fitClient" }],
  scenes: [
    scene("home")
      .detectBy(textAnchor(...))
      .transition("mode_menu", click(...)),

    scene("tower_defense_lobby")
      .handler("tower_defense")
  ],
  tasks: [
    task("tower_defense", towerDefenseHandler)
  ]
})
```

## 当前阶段
Phase 0：接口草案。

## 待确认问题
- Adapter API 是否使用 Builder 风格。
- Handler Scene 是否允许无 Anchor。
- Phase 1 是否强制 version 字段。

## 关联文档
- [Game Adapter 详细设计](../03_detailed_design/game_adapter.md)
- [SDK API 草案](sdk_api_draft.md)
- [错误模型](error_model.md)
