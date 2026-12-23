use alloc_cleanup::{format_non_empty_tags, has_matching_tag};

#[test]
fn matches_trimmed_prefix_without_empty_match() {
    let tags = vec![
        "  rust-core ".to_string(),
        "cli-tool".to_string(),
        "   ".to_string(),
    ];
    assert!(has_matching_tag(&tags, " rust"));
    assert!(has_matching_tag(&tags, "cli"));
    assert!(!has_matching_tag(&tags, "web"));
    assert!(!has_matching_tag(&tags, "   "));
    assert!(!has_matching_tag(&[], "rust"));
}

#[test]
fn formats_non_empty_trimmed_tags() {
    let tags = vec![
        "  alpha ".to_string(),
        "   ".to_string(),
        "".to_string(),
        "beta".to_string(),
    ];
    assert_eq!(format_non_empty_tags(&tags), "alpha, beta");
    assert_eq!(format_non_empty_tags(&[]), "");
}
