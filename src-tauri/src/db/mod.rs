pub mod models;
pub mod repository;

use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::Connection;

use crate::core::error::{AppError, AppResult};

const MIGRATION_0001: &str = include_str!("../../migrations/0001_init.sql");

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub(crate) fn with_conn<F, T>(&self, f: F) -> AppResult<T>
    where
        F: FnOnce(&mut Connection) -> AppResult<T>,
    {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| AppError::Database("Database mutex poisoned".into()))?;
        f(&mut guard)
    }

    fn init_schema(&self) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute_batch(MIGRATION_0001)?;

            let applied: i64 = conn.query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE version = 1",
                [],
                |row| row.get(0),
            )?;
            if applied == 0 {
                let now = Utc::now().timestamp();
                conn.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
                    [now],
                )?;
            }

            // Seed default 7 notification rules once if table is empty
            let rules_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM notification_rules", [], |row| {
                    row.get(0)
                })?;
            if rules_count == 0 {
                let defaults = [
                    ("default_below_25", "quota_below_pct", Some(25.0)),
                    ("default_below_10", "quota_below_pct", Some(10.0)),
                    ("default_exhausted", "quota_exhausted", Some(0.0)),
                    ("default_reset", "quota_reset", None),
                    ("default_renewal", "subscription_renewal_soon", Some(3.0)),
                    ("default_api_low", "api_balance_low", Some(5.0)),
                    ("default_disconnected", "account_disconnected", None),
                ];
                for (id, event_type, threshold) in defaults {
                    conn.execute(
                        "INSERT INTO notification_rules (id, account_id, event_type, threshold_value, is_enabled) VALUES (?1, NULL, ?2, ?3, 1)",
                        rusqlite::params![id, event_type, threshold],
                    )?;
                }
            }

            Ok(())
        })
    }
}
