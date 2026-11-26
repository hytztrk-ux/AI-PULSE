use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::db::Database;
use crate::providers::registry::ProviderRegistry;
use crate::security::credentials::CredentialStore;
use crate::settings::AppSettings;
use crate::sync::SyncEngine;

pub struct AppState {
    pub db: Database,
    pub credentials: CredentialStore,
    pub registry: ProviderRegistry,
    pub sync: Arc<SyncEngine>,
    pub settings: Arc<Mutex<AppSettings>>,
    pub data_dir: PathBuf,
}

impl AppState {
    pub fn new(db: Database, credentials: CredentialStore, data_dir: PathBuf) -> Self {
        let initial_settings = db.get_settings().unwrap_or_default();
        Self {
            db,
            credentials,
            registry: ProviderRegistry::with_defaults(),
            sync: Arc::new(SyncEngine::new()),
            settings: Arc::new(Mutex::new(initial_settings)),
            data_dir,
        }
    }
}
