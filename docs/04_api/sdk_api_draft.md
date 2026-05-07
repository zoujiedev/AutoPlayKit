# Rust SDK API 草案

## 目的
定义 AutoPlayKit Phase 1 的 Rust SDK 使用方式和核心公开接口草案。

## 背景
用户已确认 Phase 1 使用 Rust。API 草案应从语言中立草案调整为 Rust crate 风格，和 Cargo workspace 多 crate 结构保持一致。

## 设计原则
- `autoplaykit-core` 暴露核心 trait、类型和运行时。
- Windows 和 OpenCV 能力通过独立 crate 接入。
- 公共 API 返回结构化错误，不暴露 `anyhow`。
- 坐标必须声明 `CoordinateSpace`。
- Phase 1 API 标注 experimental。

## 最小使用流程
```rust
use autoplaykit_core::{
    adapter::GameAdapter,
    runtime::Runtime,
    navigation::NavigateStatus,
};

fn main() -> autoplaykit_core::Result<()> {
    let adapter = build_adapter();

    let runtime = Runtime::builder()
        .with_adapter(adapter)
        .with_window_provider(...)
        .with_perception_provider(...)
        .with_action_executor(...)
        .with_trace_sink(...)
        .build()?;

    let result = runtime.navigator().go_to("tower_defense_lobby")?;

    if let NavigateStatus::Handover { handler_id, scene_id } = result.status {
        runtime.task_runner().run(&handler_id, scene_id, Default::default())?;
    }

    Ok(())
}
```

## Runtime API
```rust
pub struct Runtime { /* ... */ }

impl Runtime {
    pub fn builder() -> RuntimeBuilder;
    pub fn resolve_state(&self) -> Result<RuntimeState>;
    pub fn navigator(&self) -> &Navigator;
    pub fn task_runner(&self) -> &TaskRunner;
    pub fn stop(&self, reason: StopReason) -> Result<()>;
}
```

## Provider Trait
```rust
pub trait WindowProvider {
    fn resolve(&self, target: &WindowTarget) -> Result<WindowContext>;
    fn refresh(&self, context: &WindowContext) -> Result<WindowContext>;
    fn is_foreground(&self, context: &WindowContext) -> Result<bool>;
}

pub trait PerceptionProvider {
    fn capture(&self, request: CaptureRequest) -> Result<PerceptionSnapshot>;
}

pub trait OcrProvider {
    fn recognize(&self, snapshot: &PerceptionSnapshot, region: Option<CoordinateRect>) -> Result<OcrResult>;
}

pub trait ActionExecutor {
    fn execute(&self, command: &ActionCommand, context: &ActionContext) -> Result<ActionResult>;
}

pub trait Detector {
    fn detect(&self, request: DetectionRequest) -> Result<DetectionResult>;
}
```

## 坐标 API
```rust
pub enum CoordinateSpace {
    Screen,
    Client,
    Normalized,
    Design { layout_profile: String },
    Game,
    Grid,
}

pub struct CoordinatePoint {
    pub x: f64,
    pub y: f64,
    pub space: CoordinateSpace,
}

pub struct CoordinateRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub space: CoordinateSpace,
}
```

禁止在公共 API 中使用无语义 `(x, y)` 作为动作坐标。

## Adapter API 示例
```rust
pub fn build_adapter() -> GameAdapter {
    GameAdapter::builder("example_td")
        .name("Example Tower Defense")
        .version("0.1.0")
        .window_target(WindowTarget::title_contains("Example Game"))
        .layout_profile(LayoutProfile::fit_client("default", 1920, 1080))
        .scene(
            Scene::builder("home")
                .anchor(Anchor::ocr_text(
                    "play_text",
                    CoordinateRect::normalized(0.80, 0.80, 0.15, 0.08),
                    "选择玩法",
                ))
                .transition(Transition::click(
                    "open_mode_menu",
                    "mode_menu",
                    CoordinatePoint::normalized(0.87, 0.86),
                ))
                .build()
        )
        .scene(
            Scene::builder("tower_defense_lobby")
                .handler("tower_defense")
                .build()
        )
        .task("tower_defense", tower_defense_handler)
        .build()
}
```

## TaskHandler
Phase 1 使用函数式 TaskHandler：

```rust
pub trait TaskHandler {
    fn run(&self, ctx: &mut TaskContext, params: TaskParams) -> Result<TaskResult>;
}
```

闭包或函数适配器可后续提供。

## Navigator API
```rust
impl Navigator {
    pub fn go_to(&self, target_scene_id: &str) -> Result<NavigateResult>;
    pub fn go_to_with_options(&self, target_scene_id: &str, options: NavigateOptions) -> Result<NavigateResult>;
}
```

## Phase 1 最小 API
必须覆盖：
- `Runtime` 和 `RuntimeBuilder`。
- Provider trait。
- `GameAdapter` builder。
- `Scene`、`Anchor`、`Transition`。
- `OcrDetector` 和 `OpenCvTemplateDetector`。
- `Navigator::go_to`。
- `TaskRunner::run`。
- `FileTraceSink`。

暂不覆盖：
- 配置 DSL。
- async API。
- 状态机 Task。
- 行为树。
- 多 Adapter 编排。

## 当前阶段
Phase 0：Rust API 草案。

## 待确认问题
- Builder API 的最终命名。
- TaskHandler 是否用 trait object 还是泛型注册。
- Windows/OpenCV crate 的 feature gating 策略。

## 关联文档
- [Adapter API](adapter_api.md)
- [错误模型](error_model.md)
- [ADR-0005 Rust 实现](../07_decisions/ADR-0005-implementation-language.md)
