use serde::{Deserialize, Serialize};

use crate::coordinates::Rect;
use crate::window::WindowContext;
use crate::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureRequest {
    pub region: Option<Rect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerceptionSnapshot {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub trait ScreenCapturer {
    fn capture(
        &self,
        window: &WindowContext,
        request: &CaptureRequest,
    ) -> Result<PerceptionSnapshot>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcrText {
    pub text: String,
    pub bounds: Rect,
    pub confidence: f32,
}

pub trait OcrProvider {
    fn recognize(&self, snapshot: &PerceptionSnapshot) -> Result<Vec<OcrText>>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateMatch {
    pub id: String,
    pub bounds: Rect,
    pub score: f32,
}

pub trait TemplateMatcher {
    fn find(&self, snapshot: &PerceptionSnapshot, template_id: &str) -> Result<Vec<TemplateMatch>>;
}
