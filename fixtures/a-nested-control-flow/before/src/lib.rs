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
    if let Some(raw) = input {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            if let Some(colon_idx) = trimmed.rfind(':') {
                let host = trimmed[..colon_idx].trim();
                let port_str = trimmed[colon_idx + 1..].trim();
                if !host.is_empty() {
                    match port_str.parse::<u16>() {
                        Ok(port) => {
                            if port > 0 {
                                Ok(Endpoint {
                                    host: host.to_string(),
                                    port,
                                })
                            } else {
                                Err(ParseError::ZeroPort)
                            }
                        }
                        Err(_) => Err(ParseError::InvalidPort),
                    }
                } else {
                    Err(ParseError::EmptyHost)
                }
            } else {
                Err(ParseError::MissingColon)
            }
        } else {
            Err(ParseError::Empty)
        }
    } else {
        Err(ParseError::Missing)
    }
}
