//! Async DNS resolution via `hickory-resolver`.
//!
//! Feature-gated behind `resolve_async`. Unlike the sync [`Addr::resolve`]
//! path (which uses libc `getaddrinfo`), this uses a pure-Rust DNS
//! client. It is async and supports non-A/AAAA record types if you
//! drop down to the underlying resolver directly.

use std::io;
use std::net::SocketAddr;

use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts};

use crate::{Addr, Host};

impl Addr {
    /// Asynchronously resolve the host component to socket addresses.
    ///
    /// Uses the system resolver configuration when possible, falling
    /// back to hickory's defaults. The port is filled from the
    /// address's effective port, or 0 if none is known.
    pub async fn resolve_async(&self) -> io::Result<Vec<SocketAddr>> {
        let port = self.effective_port().unwrap_or(0);
        match &self.host {
            Host::Ipv4(ip) => Ok(vec![SocketAddr::from((*ip, port))]),
            Host::Ipv6(ip) => Ok(vec![SocketAddr::from((*ip, port))]),
            Host::Domain(d) => {
                let resolver = build_resolver();
                let lookup = resolver
                    .lookup_ip(d.as_str())
                    .await
                    .map_err(io::Error::other)?;
                Ok(lookup.iter().map(|ip| SocketAddr::new(ip, port)).collect())
            }
        }
    }
}

fn build_resolver() -> TokioAsyncResolver {
    // Prefer the host's /etc/resolv.conf; fall back to hickory defaults
    // (Google/Cloudflare) if parsing fails.
    match TokioAsyncResolver::tokio_from_system_conf() {
        Ok(r) => r,
        Err(_) => TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        ),
    }
}
