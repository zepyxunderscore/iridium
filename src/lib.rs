pub mod adapters;
pub mod anchor;
pub mod config;
pub mod compositors;
pub mod services;
pub mod shell;

/// Re-export of the underlying `layer-shika` crate.
///
/// Use this escape hatch when you need access to raw Wayland types that
/// Iridium doesn't wrap yet.
pub mod raw {
    pub use layer_shika::*;
}

/// Re-export of the `chrono` crate for convenience.
///
/// Use this instead of adding `chrono` to your own `Cargo.toml`.
pub use chrono;

/// Re-export of the `slint-interpreter` crate for convenience.
///
/// Use this instead of adding `slint-interpreter` to your own `Cargo.toml`.
pub use layer_shika::slint_integration::slint_interpreter;

/// Re-export of the `slint` crate for convenience.
///
/// Use this instead of adding `slint` to your own `Cargo.toml`.
pub use layer_shika::slint_integration::slint;

/// Re-export of the `Layer` enum from layer-shika.
pub use layer_shika::Layer;

pub use config::ConfigError;
pub use anchor::{AnchorEdge, IntoAnchorEdges};
pub use compositors::{CompositorEvent, WindowDiffusion};
pub use shell::{
    Iridium, IntoSlintValue, IpcContext, Key, KeyboardMode, KeyEvent, Modifiers, MonitorPolicy,
    PropertyBatch, ShellInitializer, ShellInstance, SurfaceInitializer, TickContext,
};

/// Convenience prelude that re-exports the most common types.
///
/// ```
/// use iridium_wsl::prelude::*;
/// ```
pub mod prelude {
    pub use crate::{
        AnchorEdge, CompositorEvent, Iridium, IntoSlintValue, IpcContext, Key, KeyboardMode,
        KeyEvent, Layer, Modifiers, MonitorPolicy, PropertyBatch, ShellInitializer, ShellInstance,
        SurfaceInitializer, TickContext, WindowDiffusion,
    };
}

// Re-export the proc macros so users can `use iridium::iridium_*`.
pub use iridium_wsl_macros::{iridium_config, iridium_model, iridium_struct};

/// Unified error type for Iridium.
#[derive(Debug, thiserror::Error)]
pub enum IridiumError {
    /// The compositor could not be detected or connected to.
    #[error("compositor error: {0}")]
    Compositor(String),
    /// An error from the underlying shell library.
    #[error("shell error: {0}")]
    Shell(String),
    /// A service backend was unavailable or returned an error.
    #[error("service error: {0}")]
    Service(String),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// A config error.
    #[error("config error: {0}")]
    Config(#[from] config::ConfigError),
}
