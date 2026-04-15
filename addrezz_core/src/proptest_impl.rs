//! `proptest::Arbitrary` strategy for [`Addr`].
//!
//! Sampled `Addr`s are constructed directly from their fields so that
//! they are always well-formed, regardless of shrinking.

use proptest::prelude::*;
use proptest::sample::select;
use std::net::{Ipv4Addr, Ipv6Addr};

use crate::{Addr, Host, Scheme, Userinfo};

fn scheme_strategy() -> impl Strategy<Value = Scheme> {
    select(vec![
        Scheme::Http,
        Scheme::Https,
        Scheme::Ws,
        Scheme::Wss,
        Scheme::Ssh,
        Scheme::Sftp,
        Scheme::Ftp,
        Scheme::Postgres,
        Scheme::Redis,
        Scheme::Mongodb,
    ])
}

fn label_strategy() -> impl Strategy<Value = String> {
    "[a-z0-9]{1,12}".prop_map(|s| s.to_string())
}

fn domain_strategy() -> impl Strategy<Value = String> {
    prop::collection::vec(label_strategy(), 2..=4).prop_map(|parts| parts.join("."))
}

fn host_strategy() -> impl Strategy<Value = Host> {
    prop_oneof![
        any::<[u8; 4]>().prop_map(|o| Host::Ipv4(Ipv4Addr::from(o))),
        any::<[u8; 16]>().prop_map(|o| Host::Ipv6(Ipv6Addr::from(o))),
        domain_strategy().prop_map(Host::Domain),
    ]
}

fn userinfo_strategy() -> impl Strategy<Value = Option<Userinfo>> {
    prop::option::of(
        (label_strategy(), prop::option::of(label_strategy()))
            .prop_map(|(username, password)| Userinfo { username, password }),
    )
}

impl Arbitrary for Addr {
    type Parameters = ();
    type Strategy = BoxedStrategy<Self>;

    fn arbitrary_with(_: ()) -> Self::Strategy {
        (
            scheme_strategy(),
            userinfo_strategy(),
            host_strategy(),
            prop::option::of(1u16..=65535),
            prop::option::of(label_strategy()),
            prop::option::of(label_strategy()),
            prop::option::of(label_strategy()),
        )
            .prop_map(|(scheme, userinfo, host, port, path, query, fragment)| {
                let path = path.map(|p| format!("/{p}")).unwrap_or_else(|| "/".to_string());
                Addr {
                    scheme,
                    userinfo,
                    host,
                    port,
                    path,
                    query,
                    fragment,
                }
            })
            .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Addr;

    proptest! {
        #[test]
        fn display_is_nonempty(a in any::<Addr>()) {
            prop_assert!(!a.to_string().is_empty());
        }
    }
}
