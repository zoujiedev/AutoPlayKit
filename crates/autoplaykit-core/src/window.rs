use serde::{Deserialize, Serialize};

use crate::coordinates::Rect;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowTarget {
    pub title_contains: Option<String>,
    pub process_name: Option<String>,
}

impl WindowTarget {
    pub fn by_title(title_contains: impl Into<String>) -> Self {
        Self {
            title_contains: Some(title_contains.into()),
            process_name: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowContext {
    pub id: String,
    pub title: String,
    pub client_rect: Rect,
    pub window_rect: Rect,
    pub dpi_scale: f32,
    pub is_fullscreen_like: bool,
}

pub trait WindowProvider {
    fn find(&self, target: &WindowTarget) -> Result<WindowContext>;
    fn activate(&self, window: &WindowContext) -> Result<()>;
}
