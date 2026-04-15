use crate::{Addr, ParseError};

impl TryFrom<&Addr> for http::Uri {
    type Error = ParseError;
    fn try_from(a: &Addr) -> Result<Self, Self::Error> {
        a.to_string()
            .parse::<http::Uri>()
            .map_err(|e| ParseError::Invalid(e.to_string()))
    }
}

impl TryFrom<Addr> for http::Uri {
    type Error = ParseError;
    fn try_from(a: Addr) -> Result<Self, Self::Error> {
        (&a).try_into()
    }
}

impl TryFrom<&http::Uri> for Addr {
    type Error = ParseError;
    fn try_from(u: &http::Uri) -> Result<Self, Self::Error> {
        Addr::parse(&u.to_string())
    }
}

impl TryFrom<http::Uri> for Addr {
    type Error = ParseError;
    fn try_from(u: http::Uri) -> Result<Self, Self::Error> {
        (&u).try_into()
    }
}
