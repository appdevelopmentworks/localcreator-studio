use regex::Regex;

pub fn redact_secrets(input: &str) -> String {
    let patterns = [
        (
            r"(?i)Authorization:\s*Bearer\s+[^\s]+",
            "Authorization: Bearer [REDACTED]",
        ),
        (r"OPENROUTER_API_KEY=\S+", "OPENROUTER_API_KEY=[REDACTED]"),
        (r"GROQ_API_KEY=\S+", "GROQ_API_KEY=[REDACTED]"),
        (r"sk-or-v1-[A-Za-z0-9_-]+", "[REDACTED_OPENROUTER_KEY]"),
        (r"gsk_[A-Za-z0-9_-]+", "[REDACTED_GROQ_KEY]"),
    ];

    patterns
        .iter()
        .fold(input.to_owned(), |current, (pattern, replacement)| {
            Regex::new(pattern)
                .expect("redaction regex is valid")
                .replace_all(&current, *replacement)
                .into_owned()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_known_secret_shapes() {
        let redacted = redact_secrets(
            "Authorization: Bearer sk-or-v1-secret OPENROUTER_API_KEY=sk-or-v1-secret GROQ_API_KEY=gsk_secret",
        );

        assert!(!redacted.contains("sk-or-v1-secret"));
        assert!(!redacted.contains("gsk_secret"));
        assert!(redacted.contains("[REDACTED]"));
    }
}
