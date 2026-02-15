mod config;
mod ingestion;
mod engine;
mod signals;
mod db;
mod api;

use dotenv::dotenv;
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::broadcast;
use api::state::AppState;
use config::settings::Settings;
use db::connection::init_db;
use engine::ai_engine::get_ai_signal;
use engine::event_engine::is_significant_move;
use ingestion::binance::{connect_binance, TradeMessage};
use signals::repository::store_signal;
use api::routes::create_router;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    let settings = Settings::load();
    println!("Using AI model: {}", settings.ai_model);

    // Initialize database
    let db = init_db().await?;
    let db = Arc::new(db);

    // Create broadcast channel for live signals
    let (tx, _) = broadcast::channel(100);
    let tx = Arc::new(tx);

    // Spawn signal engine
    let db_clone = db.clone();
    let model_clone = settings.ai_model.clone();
    let tx_clone = tx.clone();

    tokio::spawn(async move {
        run_signal_engine(db_clone, tx_clone, model_clone).await;
    });

    // Start API server
    let state = AppState { db: db.clone(), tx: tx.clone() };
    let app = create_router(state);

    println!("API running on http://localhost:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn run_signal_engine(
    db: Arc<sqlx::SqlitePool>,
    tx: Arc<broadcast::Sender<String>>,
    ai_model: String,
) {
    println!("Connecting to Binance...");
    let ws_stream = connect_binance().await;
    println!("Connected.");

    let (_, mut read) = ws_stream.split();
    let mut last_price: Option<f64> = None;

    while let Some(message) = read.next().await {
        if let Ok(msg) = message {
            if msg.is_text() {
                let text = msg.into_text().unwrap();

                if let Ok(trade) =
                    serde_json::from_str::<TradeMessage>(&text)
                {
                    let price: f64 = trade.p.parse().unwrap_or(0.0);
                    println!("Current price: {}", price);

                    if let Some(prev) = last_price {
                        if is_significant_move(prev, price) {
                            println!("Price moved: {} → {}", prev, price);

                            if let Some(signal) =
                                get_ai_signal(prev, price, &ai_model).await
                            {
                                println!("AI decision: {:?}", signal);

                                if signal.store {
                                    if store_signal(&db, &signal).await.is_ok() {
                                        let json = serde_json::to_string(&signal).unwrap();
                                        let _ = tx.send(json);
                                        println!("Stored and broadcasted signal.");
                                    }
                                } else {
                                    println!("AI rejected signal.");
                                }
                            }
                        }
                    }

                    last_price = Some(price);
                }
            }
        }
    }
}
