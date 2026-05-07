use thiserror::Error;

#[derive(Debug, Error)]
pub enum AutoPlayKitError {
    #[error("window error: {0}")]
    Window(String),

    #[error("coordinate error: {0}")]
    Coordinate(String),

    #[error("perception error: {0}")]
    Perception(String),

    #[error("action error: {0}")]
    Action(String),

    #[error("scene error: {0}")]
    Scene(String),

    #[error("navigation error: {0}")]
    Navigation(String),

    #[error("task error: {0}")]
    Task(String),

    #[error("trace error: {0}")]
    Trace(String),

    #[error("adapter error: {0}")]
    Adapter(String),
}
