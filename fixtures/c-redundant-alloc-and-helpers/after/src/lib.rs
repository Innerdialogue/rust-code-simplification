pub fn has_matching_tag(tags: &[String], prefix: &str) -> bool {
    let prefix = prefix.trim();
    if prefix.is_empty() {
        return false;
    }
    tags.iter().any(|tag| tag.trim().starts_with(prefix))
}

pub fn format_non_empty_tags(tags: &[String]) -> String {
    let mut out = String::new();
    for tag in tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(tag);
    }
    out
}
