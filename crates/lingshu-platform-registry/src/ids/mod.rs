pub mod common;
pub mod registry;
pub mod registrar;

pub use common::{RegistrationResult, UserInfo};
pub use registry::{PlatformRegistry, build_registry};
pub use registrar::PlatformRegistrar;
