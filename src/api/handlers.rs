use axum::{extract::State, Json};
use serde::Serialize;

use crate::api::state::AppState;


#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StoredSignal {
    pub id: i64,
    pub signal: String,
    pub confidence: f64,
    pub reason: String,
    pub timestamp: String,
}

pub async fn get_signals(
    State(state): State<AppState>,
) -> Json<Vec<StoredSignal>> {
    let rows = sqlx::query_as::<_, StoredSignal>(
        "SELECT id, signal, confidence, reason, timestamp
         FROM signals
         ORDER BY id DESC
         LIMIT 50",
    )
    .fetch_all(&*state.db)
    .await
    .unwrap_or_default();

    Json(rows)
}

pub async fn get_latest_signal(
    State(state): State<AppState>,
) -> Json<Option<StoredSignal>> {
    let row = sqlx::query_as::<_, StoredSignal>(
        "SELECT id, signal, confidence, reason, timestamp
         FROM signals
         ORDER BY id DESC
         LIMIT 1",
    )
    .fetch_optional(&*state.db)
    .await
    .ok()
    .flatten();

    Json(row)
}
