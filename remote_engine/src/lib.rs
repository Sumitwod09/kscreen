//! `remote_engine` — the host-daemon core: screen capture + native input
//! injection, behind a platform-agnostic trait surface.
//!
//! ```text
//! remote_engine::capture::platform_capture()  -> Box<dyn ScreenCapture>
//! remote_engine::input::platform_injector()   -> Box<dyn InputInjector>
//! ```
//!
//! Neither `platform_capture()` nor `platform_injector()` touch the
//! network or the WebRTC layer — that's Phase 2's job. This crate's only
//! contract is: pull frames off the real display, and push input events
//! onto it. Everything about *how frames get to the controller* lives
//! outside this crate on purpose, so the OS-integration code here can be
//! unit-tested (see `coordinate.rs`) without a live WebRTC session.

pub mod capture;
pub mod coordinate;
pub mod error;
pub mod input;
pub mod permissions;
pub mod protocol;
pub mod service;

pub use capture::{DisplayInfo, FrameOwned, ScreenCapture};
pub use error::{EngineError, EngineResult};
pub use input::{DisplayBounds, InputEvent, InputInjector, MouseButton};
pub use permissions::{HostPermissions, PermissionController};
pub use protocol::{ControlMessage, MouseButtonPayload};
pub use service::HostDaemonService;
