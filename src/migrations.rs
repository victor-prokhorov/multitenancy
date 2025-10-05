use sqlx::PgPool;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn hash_migration(content: &str) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

async fn run_migration(
    pool: &PgPool,
    name: &str,
    sql: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let hash = hash_migration(sql);
    let existing_hash: Option<String> =
        sqlx::query_scalar("SELECT hash FROM migrations WHERE name = $1")
            .bind(name)
            .fetch_optional(pool)
            .await?;
    match existing_hash {
        None => {
            use futures::TryStreamExt;
            use sqlx::Executor;
            let mut conn = pool.acquire().await?;
            let mut stream = conn.execute_many(sql);
            while (stream.try_next().await?).is_some() {}
            sqlx::query("INSERT INTO migrations (name, hash) VALUES ($1, $2)")
                .bind(name)
                .bind(&hash)
                .execute(pool)
                .await?;
            tracing::info!("Migration `{name}` completed");
        }
        Some(stored_hash) if stored_hash != hash => {
            tracing::error!("Inconsistent state, migration `{name}` has been modified!");
            panic!("Inconsistent state, migration `{name}` has been modified!");
        }
        Some(_) => {
            tracing::debug!("Migration `{name}` already completed");
        }
    }
    Ok(())
}

pub async fn run_all(pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS migrations (
            name VARCHAR(256) PRIMARY KEY,
            hash VARCHAR(64) NOT NULL,
            executed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )",
    )
    .execute(pool)
    .await?;
    run_migration(
        pool,
        "initial_schema",
        include_str!("../migrations/initial_schema.sql"),
    )
    .await?;
    run_migration(
        pool,
        "seed_data",
        include_str!("../migrations/seed_data.sql"),
    )
    .await?;
    Ok(())
}
