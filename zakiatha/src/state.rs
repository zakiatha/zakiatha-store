use std::sync::Arc;

use crate::{config::AppConfig, db::Database, security::SecurityGuard};

pub struct AppState {
    pub db: Database,
    pub config: AppConfig,
    pub security: Arc<SecurityGuard>,
}
