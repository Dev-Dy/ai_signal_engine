use axum::{Router, routing::get};
use crate::api::state::AppState;
use crate::api::handlers::{get_signals, get_latest_signal};
use crate::api::ws::{ws_handler};

pub fn create_router(
    state: AppState
) -> Router {
    Router::new()
        .route("/signals", get(get_signals))
        .route("/signals/latest", get(get_latest_signal))
        .route("/live", get(ws_handler))
        .with_state(state)
}
