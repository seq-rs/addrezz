//! addrezz — generic, RFC-compliant address parsing with confident defaults.
//!
//! This crate is a thin facade that re-exports [`addrezz_core`] and,
//! when the `macros` feature is on, the proc macros from `addrezz_macros`.

pub use addrezz_core::{Addr, Host, HostError, ParseError, ParseOptions, Scheme, Userinfo};

// Re-export the declarative macros from core.
pub use addrezz_core::{addr, try_addr};

#[cfg(feature = "macros")]
pub use addrezz_macros::{addr as addr_proc, addrs};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facade_parse() {
        let a = Addr::parse("https://gitlab.com/").unwrap();
        assert_eq!(a.scheme, Scheme::Https);
    }

    #[test]
    fn facade_macro() {
        let a = addr!("ssh://git@gitlab.com/foo");
        assert_eq!(a.scheme, Scheme::Ssh);
    }
}
