use sqlx::SqlitePool;
use crate::signals::model::Signal;

pub async fn store_signal(db: &SqlitePool, signal: &Signal) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO signals (signal, confidence, reason) VALUES (?, ?, ?)"
    )
    .bind(&signal.signal)
    .bind(signal.confidence)
    .bind(&signal.reason)
    .execute(db)
    .await?;

    Ok(())
}