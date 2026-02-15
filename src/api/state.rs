use std::sync::Arc;
use sqlx::SqlitePool;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<SqlitePool>,
    pub tx: Arc<broadcast::Sender<String>>,
}
