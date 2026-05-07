//! Core abstractions for game automation workflows.

pub mod actions;
pub mod adapter;
pub mod coordinates;
pub mod error;
pub mod navigation;
pub mod perception;
pub mod result;
pub mod scene;
pub mod tasks;
pub mod trace;
pub mod window;

pub use error::AutoPlayKitError;
pub use result::Result;
