use sqlx::PgPool;

#[derive(Debug, thiserror::Error)]
pub enum TenantError {
    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("Tenant not found")]
    NotFound,
}

pub async fn set_tenant_schema(
    conn: &mut sqlx::pool::PoolConnection<sqlx::Postgres>,
    schema_name: &str,
) -> Result<(), TenantError> {
    sqlx::query(&format!("SET search_path TO '{schema_name}'"))
        .execute(&mut **conn)
        .await?;
    Ok(())
}

pub async fn get_tenant_schema(pool: &PgPool, schema_name: &str) -> Result<String, TenantError> {
    let tenant_schema = sqlx::query_scalar::<_, String>(
        "SELECT schema_name FROM public.tenants WHERE schema_name = $1",
    )
    .bind(schema_name)
    .fetch_optional(pool)
    .await?
    .ok_or(TenantError::NotFound)?;
    Ok(tenant_schema)
}
