pub mod contracts;
pub mod enums;
mod error;
pub mod ext;
pub mod helpers;
pub mod http;
pub mod setup;

pub use http::server::ServerBuilder;
pub use http::shutdown::{ShutdownConfig, ShutdownRegistry, ShutdownSignal};
pub use setup::state::AppState;

// Re-export core foxtive types for convenience
pub use foxtive::App;
pub use foxtive::AppBuilder;
pub use foxtive::ScopedEnv;
pub use std::sync::Arc;
