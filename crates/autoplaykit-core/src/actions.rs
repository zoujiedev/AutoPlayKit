use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::coordinates::Point;
use crate::window::WindowContext;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ActionCommand {
    Click { point: Point, button: MouseButton },
    Move { point: Point },
    KeyTap { key: String },
    TextInput { text: String },
    Wait { duration: Duration },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionStatus {
    Completed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionResult {
    pub status: ActionStatus,
    pub message: Option<String>,
}

impl ActionResult {
    pub fn completed() -> Self {
        Self {
            status: ActionStatus::Completed,
            message: None,
        }
    }
}

pub trait ActionExecutor {
    fn execute(&self, window: &WindowContext, command: &ActionCommand) -> Result<ActionResult>;
}
