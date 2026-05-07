use serde::{Deserialize, Serialize};

use crate::actions::ActionCommand;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AnchorKind {
    Text { contains: String },
    Template { id: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneAnchor {
    pub kind: AnchorKind,
    pub min_confidence: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneTransition {
    pub target_scene: String,
    pub action: ActionCommand,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneDefinition {
    pub id: String,
    pub anchors: Vec<SceneAnchor>,
    pub transitions: Vec<SceneTransition>,
}
