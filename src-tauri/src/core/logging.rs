use tracing_subscriber::EnvFilter;

pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .try_init();
}

/// Redacts API keys, bearer tokens, and header secrets before any message hits logs or UI error strings.
pub fn redact_secrets(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;

    let prefixes = [
        "sk-ant-admin-",
        "sk-ant-",
        "sk-proj-",
        "sk-or-v1-",
        "sk-or-",
        "sk-",
        "github_pat_",
        "ghp_",
        "gho_",
        "AIza",
        "xai-",
        "pplx-",
    ];

    'outer: while !rest.is_empty() {
        // Check case-insensitive Bearer token
        if rest
            .as_bytes()
            .get(..7)
            .is_some_and(|b| b.eq_ignore_ascii_case(b"bearer "))
        {
            output.push_str(&rest[..7]);
            let after = &rest[7..];
            let token_len = after
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',' || c == ';')
                .unwrap_or(after.len());
            if token_len > 0 {
                output.push_str("[REDACTED]");
                rest = &after[token_len..];
                continue;
            }
        }

        // Check case-insensitive x-api-key:
        if rest
            .as_bytes()
            .get(..10)
            .is_some_and(|b| b.eq_ignore_ascii_case(b"x-api-key:"))
        {
            output.push_str(&rest[..10]);
            let after = &rest[10..];
            let ws_len = after.len() - after.trim_start().len();
            output.push_str(&after[..ws_len]);
            let trimmed = &after[ws_len..];
            let token_len = trimmed
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',' || c == ';')
                .unwrap_or(trimmed.len());
            if token_len > 0 {
                output.push_str("[REDACTED]");
                rest = &trimmed[token_len..];
                continue;
            }
        }

        for prefix in prefixes {
            if rest.starts_with(prefix) {
                let token_len = rest
                    .find(|c: char| {
                        !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
                    })
                    .unwrap_or(rest.len());
                if token_len > prefix.len() + 4 {
                    output.push_str(prefix);
                    output.push_str("***[REDACTED]");
                    rest = &rest[token_len..];
                    continue 'outer;
                }
            }
        }

        let mut chars = rest.chars();
        if let Some(ch) = chars.next() {
            output.push(ch);
            rest = chars.as_str();
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::redact_secrets;

    #[test]
    fn redacts_common_api_keys_and_headers() {
        let raw = "Auth failed for Bearer eyJhbGciOiJIUzI1NiJ9.abc.xyz with key sk-proj-1234567890abcdef and sk-ant-api03-abcdef123456 and x-api-key: pplx-998877665544";
        let clean = redact_secrets(raw);
        assert!(!clean.contains("eyJhbGciOiJIUzI1NiJ9"));
        assert!(!clean.contains("1234567890abcdef"));
        assert!(!clean.contains("api03-abcdef123456"));
        assert!(!clean.contains("998877665544"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn handles_multibyte_turkish_utf8_without_panicking() {
        let raw = "Terminal 'claude' CLI (/tui default) statusLine bekleniyor; Claude Desktop yalnızca yerel token yazar. Bearer secret_token_123 ve x-api-key: secret_key_456";
        let clean = redact_secrets(raw);
        assert!(clean.contains("yalnızca"));
        assert!(!clean.contains("secret_token_123"));
        assert!(!clean.contains("secret_key_456"));
        assert_eq!(clean.matches("[REDACTED]").count(), 2);
    }
}
