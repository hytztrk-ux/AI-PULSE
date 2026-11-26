use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub download_url: Option<String>,
    pub notes: Option<String>,
    pub status: String, // "up_to_date" | "update_available" | "manifest_not_configured" | "error"
}

#[derive(Debug, Deserialize)]
struct ReleaseManifest {
    version: String,
    notes: Option<String>,
    download_url: Option<String>,
}

/// Opt-in manual update check against an HTTPS release manifest URL (zero unsolicited telemetry).
pub async fn check_for_updates(
    http: &reqwest::Client,
    manifest_url: Option<&str>,
) -> UpdateCheckResult {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let Some(url) = manifest_url.map(str::trim).filter(|u| u.starts_with("https://")) else {
        return UpdateCheckResult {
            current_version: current,
            latest_version: None,
            update_available: false,
            download_url: None,
            notes: None,
            status: "manifest_not_configured".into(),
        };
    };

    match http.get(url).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<ReleaseManifest>().await {
            Ok(m) => {
                let newer = is_newer_semver(&current, &m.version);
                UpdateCheckResult {
                    current_version: current,
                    latest_version: Some(m.version),
                    update_available: newer,
                    download_url: m.download_url,
                    notes: m.notes,
                    status: if newer {
                        "update_available".into()
                    } else {
                        "up_to_date".into()
                    },
                }
            }
            Err(e) => UpdateCheckResult {
                current_version: current,
                latest_version: None,
                update_available: false,
                download_url: None,
                notes: Some(format!("Invalid manifest: {e}")),
                status: "error".into(),
            },
        },
        Ok(resp) => UpdateCheckResult {
            current_version: current,
            latest_version: None,
            update_available: false,
            download_url: None,
            notes: Some(format!("HTTP {}", resp.status().as_u16())),
            status: "error".into(),
        },
        Err(e) => UpdateCheckResult {
            current_version: current,
            latest_version: None,
            update_available: false,
            download_url: None,
            notes: Some(e.without_url().to_string()),
            status: "error".into(),
        },
    }
}

pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    let parse = |s: &str| -> (u64, u64, u64) {
        let mut parts = s.trim().trim_start_matches('v').split('.');
        let maj = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let min = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let pat = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        (maj, min, pat)
    };
    parse(candidate) > parse(current)
}

#[cfg(test)]
mod tests {
    use super::is_newer_semver;

    #[test]
    fn compares_semver_cleanly() {
        assert!(is_newer_semver("0.1.0", "0.2.0"));
        assert!(is_newer_semver("0.1.0", "v0.1.1"));
        assert!(!is_newer_semver("0.2.0", "0.2.0"));
        assert!(!is_newer_semver("0.2.0", "0.1.9"));
    }
}
