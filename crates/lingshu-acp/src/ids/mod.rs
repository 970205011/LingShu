//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-acp crate.

pub use self::protocol::*;
pub use self::session::*;
pub use self::permission::*;
pub use self::server::*;

pub mod protocol;
pub mod session;
pub mod permission;
pub mod server;