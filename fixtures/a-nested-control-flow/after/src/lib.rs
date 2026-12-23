use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Missing,
    Empty,
    MissingColon,
    EmptyHost,
    InvalidPort,
    ZeroPort,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => write!(f, "endpoint is missing"),
            Self::Empty => write!(f, "endpoint is empty"),
            Self::MissingColon => write!(f, "expected host:port"),
            Self::EmptyHost => write!(f, "host cannot be empty"),
            Self::InvalidPort => write!(f, "port is not a valid u16"),
            Self::ZeroPort => write!(f, "port must be non-zero"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_endpoint(input: Option<&str>) -> Result<Endpoint, ParseError> {
    let Some(raw) = input else {
        return Err(ParseError::Missing);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let Some((raw_host, raw_port)) = trimmed.rsplit_once(':') else {
        return Err(ParseError::MissingColon);
    };
    let host = raw_host.trim();
    if host.is_empty() {
        return Err(ParseError::EmptyHost);
    }
    let port = raw_port
        .trim()
        .parse::<u16>()
        .map_err(|_| ParseError::InvalidPort)?;
    if port == 0 {
        return Err(ParseError::ZeroPort);
    }
    Ok(Endpoint {
        host: host.to_string(),
        port,
    })
}
