fn trim_wrapper(input: &str) -> &str {
    input.trim()
}

pub fn has_matching_tag(tags: &[String], prefix: &str) -> bool {
    let copied_tags: Vec<String> = tags.iter().map(|t| t.clone()).collect();
    let owned_prefix = trim_wrapper(prefix).to_string();
    if owned_prefix.is_empty() {
        return false;
    }
    let mut matched = false;
    for tag in copied_tags {
        let cleaned = trim_wrapper(&tag).to_string();
        if cleaned.starts_with(&owned_prefix) {
            matched = true;
            break;
        }
    }
    if matched == true {
        true
    } else {
        false
    }
}

pub fn format_non_empty_tags(tags: &[String]) -> String {
    let mut cleaned: Vec<String> = Vec::new();
    for tag in tags {
        let owned = trim_wrapper(tag).to_string();
        if owned.is_empty() == false {
            cleaned.push(owned);
        }
    }
    let joined = cleaned.join(", ");
    joined.clone()
}
