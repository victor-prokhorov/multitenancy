use super::tenant;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
    Json,
};
use serde_json::json;
use sqlx::PgPool;

pub async fn tenant_middleware(
    State(pool): State<PgPool>,
    mut request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let tenant_header = request
        .headers()
        .get("Tenant-ID")
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid tenant header"})),
            )
        })?
        .to_str()
        .map_err(|err| {
            tracing::error!("Failed to convert header to string: {err}");
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid tenant header"})),
            )
        })?
        .to_string();
    tenant::get_tenant_schema(&pool, &tenant_header)
        .await
        .map_err(|err| {
            tracing::error!("{err}");
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid tenant header"})),
            )
        })?;
    tenant::set_tenant_schema(&pool, &tenant_header)
        .await
        .map_err(|err| {
            tracing::error!("{err}");
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid tenant header"})),
            )
        })?;
    request.extensions_mut().insert(tenant_header);
    Ok(next.run(request).await)
}
