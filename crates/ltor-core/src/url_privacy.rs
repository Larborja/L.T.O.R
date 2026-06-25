/// Extract a URL scheme before generic host rewriting is applied.
pub fn raw_url_scheme(raw: &str) -> Option<&str> {
    if let Some(index) = raw.find("://") {
        let scheme = &raw[..index];
        return (!scheme.is_empty()).then_some(scheme);
    }

    if let Some((scheme, rest)) = raw.split_once(':') {
        if !scheme.is_empty() && !rest.starts_with('/') {
            return Some(scheme);
        }
    }

    None
}

/// Returns true when text avoids positive guaranteed-anonymity claims.
pub fn text_avoids_guaranteed_anonymity_claims(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();

    if lower.contains("guaranteed anonymous") || lower.contains("untraceable") {
        return false;
    }

    if lower.contains("does not guarantee")
        || lower.contains("do not guarantee")
        || lower.contains("doesn't guarantee")
        || lower.contains("don't guarantee")
    {
        return true;
    }

    !lower.contains("guarantee anonymity") && !lower.contains("guarantees anonymity")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_url_scheme_detects_mailto_and_magnet() {
        assert_eq!(raw_url_scheme("mailto:test@example.com"), Some("mailto"));
        assert_eq!(
            raw_url_scheme("magnet:?xt=urn:btih:example"),
            Some("magnet")
        );
        assert_eq!(raw_url_scheme("https://example.com"), Some("https"));
        assert_eq!(raw_url_scheme("example.com"), None);
    }

    #[test]
    fn disclaimer_text_is_not_treated_as_positive_claim() {
        assert!(text_avoids_guaranteed_anonymity_claims(
            "It does not guarantee anonymity."
        ));
        assert!(text_avoids_guaranteed_anonymity_claims(
            "Security levels reduce risk but do not guarantee anonymity against all adversaries."
        ));
        assert!(!text_avoids_guaranteed_anonymity_claims(
            "This feature guarantees anonymity for all users."
        ));
    }
}
