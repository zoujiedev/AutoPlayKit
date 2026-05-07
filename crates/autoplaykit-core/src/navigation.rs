use serde::{Deserialize, Serialize};

use crate::scene::SceneDefinition;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NavigationStatus {
    AlreadyThere,
    Reached,
    Unreachable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationResult {
    pub status: NavigationStatus,
    pub visited_scenes: Vec<String>,
}

pub trait Navigator {
    fn navigate_to(
        &self,
        scenes: &[SceneDefinition],
        target_scene: &str,
    ) -> Result<NavigationResult>;
}
