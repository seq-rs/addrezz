//! Whois lookups via the `whoizz` crate.
//!
//! This inherent method is gated on the `whois` feature. IP literals
//! return an error: whois for IP blocks must go to a Regional Internet
//! Registry (RIPE, ARIN, etc.) using a different protocol flow than
//! TLD-registry whois, and is not yet supported.

pub use whoizz::{WhoisError, WhoisResponse};

use crate::{Addr, Host};

impl Addr {
    /// Look up whois information for this address.
    ///
    /// Blocks on the network. Only domain hosts are supported; IP
    /// literals return [`WhoisError::NoTld`].
    pub fn whois(&self) -> Result<WhoisResponse, WhoisError> {
        match &self.host {
            Host::Domain(d) => whoizz::lookup(d),
            Host::Ipv4(ip) => Err(WhoisError::NoTld(ip.to_string())),
            Host::Ipv6(ip) => Err(WhoisError::NoTld(ip.to_string())),
        }
    }
}
