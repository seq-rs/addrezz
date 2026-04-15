#[cfg(all(feature = "default_https", feature = "default_http"))]
compile_error!("features `default_https` and `default_http` are mutually exclusive");

mod error;
mod host;
mod options;
mod scheme;
mod userinfo;

pub use error::{HostError, ParseError};
pub use host::Host;
pub use options::ParseOptions;
pub use scheme::Scheme;
pub use userinfo::Userinfo;
