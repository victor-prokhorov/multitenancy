use crate::models::Item;
use crate::models::Purchase;

use super::models;
use sqlx::PgPool;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use models::User;

#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    #[error("Database error during migration: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Inconsistent schema: migration '{0}' has been modified")]
    InconsistentSchema(String),
    #[error("Inconsistent data: {0}")]
    InconsistentData(String),
}

fn hash_migration(content: &str) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

#[tracing::instrument(skip(pool, sql), fields(migration_name = %name, migration_hash))]
async fn run_migration(pool: &PgPool, name: &str, sql: &str) -> Result<(), MigrationError> {
    let hash = hash_migration(sql);
    tracing::Span::current().record("migration_hash", &hash);

    tracing::info!("Checking migration status");
    let existing_hash: Option<String> =
        sqlx::query_scalar("SELECT hash FROM migrations WHERE name = $1")
            .bind(name)
            .fetch_optional(pool)
            .await?;
    match existing_hash {
        None => {
            tracing::info!("Running new migration '{name}'");
            use futures::TryStreamExt;
            use sqlx::Executor;
            let mut tx = pool.begin().await?;
            let mut statements = 0;
            let mut rows_affected = 0;
            {
                let mut stream = tx.execute_many(sql);
                while let Some(result) = stream.try_next().await? {
                    statements += 1;
                    rows_affected += result.rows_affected();
                }
            }
            sqlx::query("INSERT INTO migrations (name, hash) VALUES ($1, $2)")
                .bind(name)
                .bind(&hash)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            tracing::info!("Migration '{name}' completed successfully");
            tracing::info!("{statements} statements executed");
            tracing::info!("{rows_affected} rows affected");
        }
        Some(stored_hash) if stored_hash != hash => {
            tracing::error!("Inconsistent state, migration '{name}' has been modified");
            return Err(MigrationError::InconsistentSchema(name.to_string()));
        }
        Some(_) => {
            tracing::debug!("Migration '{name}' already applied (hash matches)");
        }
    }
    Ok(())
}

#[tracing::instrument(skip(pool))]
pub async fn run_all(pool: &PgPool) -> Result<(), MigrationError> {
    tracing::info!("Starting database migrations");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS migrations (
            name VARCHAR(256) PRIMARY KEY,
            hash VARCHAR(64) NOT NULL,
            executed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )",
    )
    .execute(pool)
    .await?;

    tracing::info!("Migrations table ready");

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
    run_migration(
        pool,
        "create_tenants",
        include_str!("../migrations/create_tenants.sql"),
    )
    .await?;
    run_migration(
        pool,
        "migrate_acme_to_tenant",
        include_str!("../migrations/migrate_acme_to_tenant.sql"),
    )
    .await?;
    remove_acme_data_from_public(pool).await?;
    run_migration(
        pool,
        "create_ajax_tenant",
        include_str!("../migrations/create_ajax_tenant.sql"),
    )
    .await?;
    let tenants = sqlx::query_scalar::<_, String>("SELECT schema_name FROM public.tenants")
        .fetch_all(pool)
        .await?;
    for tenant in tenants {
        run_migration(
            pool,
            &format!("add_{tenant}_idempotency_table"),
            &format!(
                include_str!("../migrations/add_idempotency_table.sql"),
                tenant
            ),
        )
        .await?;
    }
    Ok(())
}

async fn remove_acme_data_from_public(pool: &PgPool) -> Result<(), MigrationError> {
    if let Ok(users) = sqlx::query_as::<_, User>("SELECT * FROM public.users ORDER BY created_at")
        .fetch_all(pool)
        .await
    {
        let acme_users =
            sqlx::query_as::<_, User>("SELECT * FROM acme_corporation.users ORDER BY created_at")
                .fetch_all(pool)
                .await?;
        if users != acme_users {
            tracing::error!("Inconsistent state, failed to migrate acme to tenant");
            return Err(MigrationError::InconsistentData(
                "Failed to migrate acme to tenant: user data mismatch".to_string(),
            ));
        }
    }
    if let Ok(items) = sqlx::query_as::<_, Item>("SELECT * FROM public.items ORDER BY created_at")
        .fetch_all(pool)
        .await
    {
        let acme_items =
            sqlx::query_as::<_, Item>("SELECT * FROM acme_corporation.items ORDER BY created_at")
                .fetch_all(pool)
                .await?;
        if items != acme_items {
            tracing::error!("Inconsistent state, failed to migrate acme to tenant");
            return Err(MigrationError::InconsistentData(
                "Failed to migrate acme to tenant: item data mismatch".to_string(),
            ));
        }
    }
    if let Ok(purchases) =
        sqlx::query_as::<_, Purchase>("SELECT * FROM public.purchases ORDER BY created_at")
            .fetch_all(pool)
            .await
    {
        let acme_purchases = sqlx::query_as::<_, Purchase>(
            "SELECT * FROM acme_corporation.purchases ORDER BY created_at",
        )
        .fetch_all(pool)
        .await?;
        if purchases != acme_purchases {
            tracing::error!("Inconsistent state, failed to migrate acme to tenant");
            return Err(MigrationError::InconsistentData(
                "Failed to migrate acme to tenant: purchase data mismatch".to_string(),
            ));
        }
    }
    run_migration(
        pool,
        "remove_acme_data_from_public",
        include_str!("../migrations/remove_acme_data_from_public.sql"),
    )
    .await?;

    tracing::info!("All migrations completed successfully");
    Ok(())
}
