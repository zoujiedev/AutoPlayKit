use serde::{Deserialize, Serialize};

use crate::actions::ActionCommand;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TraceEventKind {
    TaskStarted { task_id: String },
    SceneDetected { scene_id: String, confidence: f32 },
    ActionIssued { command: ActionCommand },
    TaskFinished { task_id: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceEvent {
    pub timestamp_ms: u64,
    pub kind: TraceEventKind,
}

pub trait TraceSink {
    fn record(&self, event: &TraceEvent) -> Result<()>;
}
