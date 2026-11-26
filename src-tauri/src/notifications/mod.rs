use chrono::Utc;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::db::models::{Account, QuotaBucket};
use crate::db::Database;
use crate::quota::QuotaCategory;
use crate::settings::Language;

pub fn evaluate_account_notifications(
    app: Option<&AppHandle>,
    db: &Database,
    account: &Account,
    prev_buckets: &[QuotaBucket],
    new_buckets: &[QuotaBucket],
    prev_status: &str,
    new_status: &str,
    lang: Language,
) {
    let Ok(rules) = db.list_notification_rules() else {
        return;
    };
    let now = Utc::now().timestamp();
    let day_bucket = now / 86400;
    let is_tr = lang == Language::Tr;

    // 1. Disconnected transition
    if prev_status != "disconnected" && new_status == "disconnected" {
        let enabled = rules
            .iter()
            .any(|r| r.is_enabled && r.event_type == "account_disconnected");
        if enabled {
            let dedup = format!("{}:disconnected:{}", account.id, now / 3600);
            let title = if is_tr {
                format!("AI Pulse — Bağlantı Kesildi: {}", account.display_name)
            } else {
                format!("AI Pulse — Disconnected: {}", account.display_name)
            };
            let body = if is_tr {
                "Hesap senkronizasyonu başarısız oldu; lütfen kimlik bilgilerini veya ağ bağlantısını kontrol edin."
            } else {
                "Account sync failed; check credentials or network connectivity."
            };
            emit_once(app, db, &account.id, "account_disconnected", &dedup, &title, body);
        }
    }

    // 2. Bucket-level quota & balance rules
    for b in new_buckets {
        let reset_scope = b.reset_at.unwrap_or(day_bucket);
        if let Some(pct) = b.remaining_percent {
            // Exhausted
            if pct <= 0.01
                && rules
                    .iter()
                    .any(|r| r.is_enabled && r.event_type == "quota_exhausted")
            {
                let dedup = format!("{}:{}:exhausted:{}", account.id, b.bucket_key, reset_scope);
                let title = if is_tr {
                    format!("Kota Tükendi: {}", account.display_name)
                } else {
                    format!("Quota Exhausted: {}", account.display_name)
                };
                let body = if is_tr {
                    format!("{} kotası tamamen tükendi (%0).", b.label)
                } else {
                    format!("{} quota is completely exhausted (0%).", b.label)
                };
                emit_once(app, db, &account.id, "quota_exhausted", &dedup, &title, &body);
            } else {
                // Below threshold rules (e.g. 25% and 10%) — pick strictest matching threshold first
                let mut matching: Vec<_> = rules
                    .iter()
                    .filter(|r| {
                        r.is_enabled
                            && r.event_type == "quota_below_pct"
                            && r.threshold_value.map(|t| pct <= t).unwrap_or(false)
                    })
                    .collect();
                matching.sort_by(|a, b_rule| {
                    a.threshold_value
                        .unwrap_or(100.0)
                        .partial_cmp(&b_rule.threshold_value.unwrap_or(100.0))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                if let Some(rule) = matching.first() {
                    let thr = rule.threshold_value.unwrap_or(25.0);
                    let dedup = format!(
                        "{}:{}:below_{}:{}",
                        account.id, b.bucket_key, thr as i64, reset_scope
                    );
                    let title = if is_tr {
                        format!("Düşük Kota Uyarısı: {}", account.display_name)
                    } else {
                        format!("Low Quota Alert: {}", account.display_name)
                    };
                    let body = if is_tr {
                        format!("{} kalan kullanım %{} (%{} eşiği).", b.label, pct.round(), thr as i64)
                    } else {
                        format!("{} remaining at {}% (below {}% threshold).", b.label, pct.round(), thr as i64)
                    };
                    emit_once(app, db, &account.id, "quota_below_pct", &dedup, &title, &body);
                }
            }

            // Quota reset check against previous state
            if pct >= 95.0 {
                if let Some(prev) = prev_buckets.iter().find(|p| p.bucket_key == b.bucket_key) {
                    let was_depleted = prev.remaining_percent.map(|p| p < 85.0).unwrap_or(false);
                    if was_depleted
                        && rules
                            .iter()
                            .any(|r| r.is_enabled && r.event_type == "quota_reset")
                    {
                        let dedup = format!("{}:{}:reset:{}", account.id, b.bucket_key, reset_scope);
                        let title = if is_tr {
                            format!("Kota Yenilendi: {}", account.display_name)
                        } else {
                            format!("Quota Reset: {}", account.display_name)
                        };
                        let body = if is_tr {
                            format!("{} limiti yenilendi (%{} hazır).", b.label, pct.round())
                        } else {
                            format!("{} quota reset ({}% available).", b.label, pct.round())
                        };
                        emit_once(app, db, &account.id, "quota_reset", &dedup, &title, &body);
                    }
                }
            }
        }

        // API low balance
        if b.category == QuotaCategory::ApiBalance {
            if let Some(rem_val) = b.remaining_value {
                for rule in rules
                    .iter()
                    .filter(|r| r.is_enabled && r.event_type == "api_balance_low")
                {
                    let thr = rule.threshold_value.unwrap_or(5.0);
                    if rem_val <= thr {
                        let dedup = format!(
                            "{}:{}:api_low:{}:{}",
                            account.id, b.bucket_key, thr as i64, day_bucket
                        );
                        let title = if is_tr {
                            format!("Kritik API Bakiyesi: {}", account.display_name)
                        } else {
                            format!("Low API Balance: {}", account.display_name)
                        };
                        let body = if is_tr {
                            format!("{} kalan bakiye: {:.2}.", b.label, rem_val)
                        } else {
                            format!("{} remaining balance: {:.2}.", b.label, rem_val)
                        };
                        emit_once(app, db, &account.id, "api_balance_low", &dedup, &title, &body);
                    }
                }
            }
        }
    }

    // 3. Subscription renewal approaching
    if let Ok(Some(sub)) = db.get_subscription_for_account(&account.id) {
        if let Some(renewal) = sub.renewal_date {
            let days_left = (renewal - now) / 86400;
            for rule in rules
                .iter()
                .filter(|r| r.is_enabled && r.event_type == "subscription_renewal_soon")
            {
                let thr_days = rule.threshold_value.unwrap_or(3.0) as i64;
                if (0..=thr_days).contains(&days_left) {
                    let dedup = format!("{}:renewal:{}", account.id, renewal);
                    let title = if is_tr {
                        format!("Abonelik Yenileme Yaklaşıyor: {}", account.display_name)
                    } else {
                        format!("Subscription Renewal Soon: {}", account.display_name)
                    };
                    let body = if is_tr {
                        format!("{} planı {} gün içinde yenilenecek.", sub.plan_name, days_left)
                    } else {
                        format!("{} renews in {} day(s).", sub.plan_name, days_left)
                    };
                    emit_once(
                        app,
                        db,
                        &account.id,
                        "subscription_renewal_soon",
                        &dedup,
                        &title,
                        &body,
                    );
                }
            }
        }
    }
}

fn emit_once(
    app: Option<&AppHandle>,
    db: &Database,
    account_id: &str,
    event_type: &str,
    dedup_key: &str,
    title: &str,
    body: &str,
) {
    if let Ok(true) = db.insert_notification_if_new(account_id, event_type, dedup_key, title, body) {
        if let Some(handle) = app {
            let _ = handle.notification().builder().title(title).body(body).show();
        }
    }
}
