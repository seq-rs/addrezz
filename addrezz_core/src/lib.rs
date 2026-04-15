#[cfg(all(feature = "default_https", feature = "default_http"))]
compile_error!("features `default_https` and `default_http` are mutually exclusive");

mod addr;
mod error;
mod host;
mod macros;
mod options;
mod parser;
mod scheme;
mod userinfo;

pub use addr::Addr;
pub use error::{HostError, ParseError};
pub use host::Host;
pub use options::ParseOptions;
pub use scheme::Scheme;
pub use userinfo::Userinfo;
