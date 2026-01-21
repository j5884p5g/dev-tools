//! Dev Tools Library
//!
//! A multi-utility suite for development workflow management featuring:
//! - Projects: Manage Scala/sbt projects
//! - Docker: Manage Docker containers (coming soon)
//! - Database: Database operations (coming soon)

pub mod app;
pub mod message;
pub mod model;
pub mod settings;
pub mod theme;
pub mod utils;
pub mod view;

// Re-export main types for convenience
pub use app::DevToolsApp;
pub use message::Message;
pub use model::{AppState, Tab};
pub use theme::ThemeMode;





























