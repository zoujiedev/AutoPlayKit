# 未来配置 DSL 方向

## 目的
记录配置 DSL 的长期方向，同时明确 Phase 1-3 不正式设计和实现 DSL。

## 背景
配置 DSL 有利于任务共享和非程序员使用，但如果在代码 API 稳定前设计，会导致 schema 频繁变更。项目已决策代码 SDK 优先，DSL 后置。

## 决策
Phase 1-3：
- 使用代码 SDK。
- 不承诺稳定配置 schema。

Phase 4：
- 从稳定代码 API 反推 DSL。
- 设计 TOML/YAML/JSON 中的一种或多种表示。

## DSL 应覆盖的内容
长期可覆盖：
- windowTarget。
- layoutProfiles。
- scenes。
- anchors。
- transitions。
- overlays。
- interruptions。
- simple tasks。
- retry policy。

不适合早期 DSL 化：
- 复杂 TaskHandler。
- 领域策略算法。
- 自定义 Detector。
- 复杂 Recovery。

## 可能形态
```yaml
game:
  id: example_td
  name: Example Tower Defense

window:
  title: Example Game
  matchMode: contains

layout:
  baseWidth: 1920
  baseHeight: 1080
  scaleMode: fitClient

scenes:
  - id: home
    anchors:
      - id: play_button_text
        type: text
        region:
          space: normalized
          rect: [0.80, 0.80, 0.15, 0.08]
        text: 选择玩法
    transitions:
      - to: mode_menu
        action:
          type: click
          target:
            space: normalized
            point: [0.87, 0.86]
```

## 设计约束
- DSL 必须保留 CoordinateSpace。
- DSL 不能绕过 Adapter 校验。
- DSL 应能编译成 GameAdapter。
- DSL 应支持 schema version。

## 当前阶段
Phase 0：方向记录。

## 待确认问题
- 使用 YAML、TOML 还是 JSON。
- 是否支持从代码 Adapter 导出 DSL。
- 是否需要可视化工具生成 DSL。

## 关联文档
- [ADR-0003 代码 SDK 优先](../07_decisions/ADR-0003-code-sdk-first.md)
- [SDK API 草案](sdk_api_draft.md)
