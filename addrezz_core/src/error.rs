use thiserror::Error;

/// Errors produced when parsing an address.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ParseError {
    #[error("input is empty")]
    Empty,

    #[error("missing host")]
    MissingHost,

    #[error("invalid scheme: {0}")]
    InvalidScheme(String),

    #[error("invalid host: {0}")]
    InvalidHost(#[from] HostError),

    #[error("invalid port: {0}")]
    InvalidPort(String),

    #[error("invalid address: {0}")]
    Invalid(String),
}

/// Errors specific to host parsing.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HostError {
    #[error("empty host")]
    Empty,
    #[error("malformed IPv6 literal: {0}")]
    BadIpv6(String),
    #[error("malformed domain: {0}")]
    BadDomain(String),
}
