//! Shared error type for the engine. Every backend maps its native error
//! type into one of these variants at the module boundary so callers
//! (the daemon's session loop) never have to match on OS-specific types.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("capture backend init failed: {0}")]
    CaptureInit(String),
    #[error("frame capture failed: {0}")]
    CaptureFrame(String),
    #[error("input injection failed: {0}")]
    InputInject(String),
    #[error("operation not yet implemented on this platform")]
    Unsupported,
}

pub type EngineResult<T> = Result<T, EngineError>;
