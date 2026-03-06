//! OpenIDE Core Library
//! 
//! Provides core types, traits, and utilities for the IDE.

pub mod types;
pub mod config;
pub mod error;
pub mod events;
pub mod state;

pub use types::*;
pub use config::*;
pub use error::*;
pub use events::*;
pub use state::*;

/// Prelude for commonly used types
pub mod prelude {
    pub use crate::types::*;
    pub use crate::error::{Result, Error};
    pub use crate::config::Config;
}
