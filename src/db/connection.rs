use sqlx::SqlitePool;

pub async fn init_db() -> Result<SqlitePool, sqlx::Error> {
    let db = SqlitePool::connect("sqlite://./signals.db").await?;

    // Create table if not exists
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS signals (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            signal TEXT,
            confidence REAL,
            reason TEXT,
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
        )"
    )
    .execute(&db)
    .await?;

    Ok(db)
}