use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaCategory {
    SubscriptionQuota,
    ApiBalance,
    ApiSpendLimit,
}

impl QuotaCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SubscriptionQuota => "subscription_quota",
            Self::ApiBalance => "api_balance",
            Self::ApiSpendLimit => "api_spend_limit",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "api_balance" => Self::ApiBalance,
            "api_spend_limit" => Self::ApiSpendLimit,
            _ => Self::SubscriptionQuota,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowType {
    Hourly,
    FiveHour,
    Daily,
    Weekly,
    Monthly,
    Lifetime,
    Custom,
}

impl WindowType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hourly => "hourly",
            Self::FiveHour => "five_hour",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Lifetime => "lifetime",
            Self::Custom => "custom",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "hourly" => Self::Hourly,
            "five_hour" => Self::FiveHour,
            "daily" => Self::Daily,
            "weekly" => Self::Weekly,
            "monthly" => Self::Monthly,
            "lifetime" => Self::Lifetime,
            _ => Self::Custom,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaUnit {
    Tokens,
    Requests,
    Messages,
    Credits,
    Usd,
    Cny,
    Eur,
    Try,
    Percent,
}

impl QuotaUnit {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tokens => "tokens",
            Self::Requests => "requests",
            Self::Messages => "messages",
            Self::Credits => "credits",
            Self::Usd => "usd",
            Self::Cny => "cny",
            Self::Eur => "eur",
            Self::Try => "try",
            Self::Percent => "percent",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "tokens" => Self::Tokens,
            "requests" => Self::Requests,
            "messages" => Self::Messages,
            "credits" => Self::Credits,
            "usd" => Self::Usd,
            "cny" => Self::Cny,
            "eur" => Self::Eur,
            "try" => Self::Try,
            _ => Self::Percent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataStatus {
    Verified,
    Estimated,
    Manual,
    Unavailable,
    Disconnected,
}

impl DataStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Estimated => "estimated",
            Self::Manual => "manual",
            Self::Unavailable => "unavailable",
            Self::Disconnected => "disconnected",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "verified" => Self::Verified,
            "estimated" => Self::Estimated,
            "manual" => Self::Manual,
            "disconnected" => Self::Disconnected,
            _ => Self::Unavailable,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthLevel {
    Healthy,     // 50 - 100%
    Moderate,    // 25 - 49%
    Low,         // 10 - 24%
    Critical,    // 0 - 9%
    Unavailable, // None / unavailable / disconnected
}

/// Computes remaining percentage cleanly without fabricating values when limit is unknown or zero.
pub fn compute_remaining_percent(
    limit: Option<f64>,
    used: Option<f64>,
    remaining: Option<f64>,
    explicit_percent: Option<f64>,
) -> Option<f64> {
    if let Some(pct) = explicit_percent {
        if pct.is_finite() {
            return Some(pct.clamp(0.0, 100.0));
        }
    }
    let lim = limit?;
    if !lim.is_finite() || lim <= 0.0 {
        return None;
    }
    if let Some(rem) = remaining {
        if rem.is_finite() {
            return Some(((rem / lim) * 100.0).clamp(0.0, 100.0));
        }
    }
    if let Some(u) = used {
        if u.is_finite() {
            return Some((((lim - u) / lim) * 100.0).clamp(0.0, 100.0));
        }
    }
    None
}

/// Maps remaining percentage to semantic health band:
/// 50–100: Healthy (green)
/// 25–49: Moderate (yellow)
/// 10–24: Low (orange)
/// 0–9: Critical (red)
/// None / Unavailable / Disconnected: Unavailable (gray)
pub fn classify_health_level(
    remaining_percent: Option<f64>,
    data_status: DataStatus,
) -> HealthLevel {
    if matches!(
        data_status,
        DataStatus::Unavailable | DataStatus::Disconnected
    ) {
        return HealthLevel::Unavailable;
    }
    match remaining_percent {
        Some(pct) if pct >= 50.0 => HealthLevel::Healthy,
        Some(pct) if pct >= 25.0 => HealthLevel::Moderate,
        Some(pct) if pct >= 10.0 => HealthLevel::Low,
        Some(pct) if pct >= 0.0 => HealthLevel::Critical,
        _ => HealthLevel::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::{classify_health_level, compute_remaining_percent, DataStatus, HealthLevel};

    #[test]
    fn health_bands_match_specification() {
        assert_eq!(
            classify_health_level(Some(100.0), DataStatus::Verified),
            HealthLevel::Healthy
        );
        assert_eq!(
            classify_health_level(Some(50.0), DataStatus::Verified),
            HealthLevel::Healthy
        );
        assert_eq!(
            classify_health_level(Some(49.9), DataStatus::Manual),
            HealthLevel::Moderate
        );
        assert_eq!(
            classify_health_level(Some(25.0), DataStatus::Estimated),
            HealthLevel::Moderate
        );
        assert_eq!(
            classify_health_level(Some(24.9), DataStatus::Verified),
            HealthLevel::Low
        );
        assert_eq!(
            classify_health_level(Some(10.0), DataStatus::Verified),
            HealthLevel::Low
        );
        assert_eq!(
            classify_health_level(Some(9.9), DataStatus::Verified),
            HealthLevel::Critical
        );
        assert_eq!(
            classify_health_level(Some(0.0), DataStatus::Verified),
            HealthLevel::Critical
        );
        assert_eq!(
            classify_health_level(None, DataStatus::Verified),
            HealthLevel::Unavailable
        );
        assert_eq!(
            classify_health_level(Some(80.0), DataStatus::Unavailable),
            HealthLevel::Unavailable
        );
        assert_eq!(
            classify_health_level(Some(80.0), DataStatus::Disconnected),
            HealthLevel::Unavailable
        );
    }

    #[test]
    fn computes_percent_from_used_or_remaining() {
        assert_eq!(
            compute_remaining_percent(Some(200.0), Some(50.0), None, None),
            Some(75.0)
        );
        assert_eq!(
            compute_remaining_percent(Some(100.0), None, Some(22.5), None),
            Some(22.5)
        );
        assert_eq!(
            compute_remaining_percent(None, None, None, None),
            None
        );
    }
}
