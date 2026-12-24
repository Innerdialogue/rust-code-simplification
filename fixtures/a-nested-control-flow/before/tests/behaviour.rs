use nested_guard::{parse_endpoint, Endpoint, ParseError};

#[test]
fn parses_valid_endpoint_with_whitespace() {
    let ep = parse_endpoint(Some("  example.org : 8080  ")).unwrap();
    assert_eq!(
        ep,
        Endpoint {
            host: "example.org".to_string(),
            port: 8080,
        }
    );
}

#[test]
fn rejects_missing_and_empty_inputs() {
    assert_eq!(parse_endpoint(None), Err(ParseError::Missing));
    assert_eq!(parse_endpoint(Some("   ")), Err(ParseError::Empty));
}

#[test]
fn rejects_malformed_host_and_port() {
    assert_eq!(
        parse_endpoint(Some("localhost")),
        Err(ParseError::MissingColon)
    );
    assert_eq!(parse_endpoint(Some(" :8080")), Err(ParseError::EmptyHost));
    assert_eq!(
        parse_endpoint(Some("host:abc")),
        Err(ParseError::InvalidPort)
    );
    assert_eq!(parse_endpoint(Some("host:0")), Err(ParseError::ZeroPort));
}

#[test]
fn error_messages_stay_exact() {
    assert_eq!(ParseError::Missing.to_string(), "endpoint is missing");
    assert_eq!(ParseError::ZeroPort.to_string(), "port must be non-zero");
}
