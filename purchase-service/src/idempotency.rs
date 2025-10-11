use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdempotencyRecord {
    pub key: Uuid,
    pub response_body: serde_json::Value,
    pub status_code: i32,
}

pub async fn check_idempotency_key(
    conn: &mut PgConnection,
    key: Uuid,
) -> Result<Option<IdempotencyRecord>, sqlx::Error> {
    tracing::debug!("Checking idempotency key: {}", key);
    let record = sqlx::query_as::<_, (Uuid, serde_json::Value, i32)>(
        "SELECT key, response_body, status_code FROM idempotency WHERE key = $1",
    )
    .bind(key)
    .fetch_optional(conn)
    .await?;
    if let Some((key, _response_body, status_code)) = &record {
        tracing::info!("Idempotency key found: {} with status {}", key, status_code);
    } else {
        tracing::debug!("Idempotency key not found: {}", key);
    }
    Ok(
        record.map(|(key, response_body, status_code)| IdempotencyRecord {
            key,
            response_body,
            status_code,
        }),
    )
}

pub async fn store_idempotency_record(
    tx: &mut Transaction<'_, Postgres>,
    key: Uuid,
    response_body: serde_json::Value,
    status_code: StatusCode,
) -> Result<(), sqlx::Error> {
    tracing::info!(
        "Storing idempotency record: key={}, status={}",
        key,
        status_code.as_u16()
    );
    sqlx::query(
        "INSERT INTO idempotency (key, response_body, status_code)
         VALUES ($1, $2, $3)
         ON CONFLICT (key) DO NOTHING",
    )
    .bind(key)
    .bind(response_body)
    .bind(i32::from(status_code.as_u16()))
    .execute(&mut **tx)
    .await?;
    tracing::debug!("Idempotency record stored successfully");
    Ok(())
}
