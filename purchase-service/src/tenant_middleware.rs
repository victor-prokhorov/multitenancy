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
use uuid::Uuid;

#[derive(Clone)]
pub struct RequestContext {
    pub tenant_id: String,
    pub request_id: Uuid,
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn tenant_middleware(
    State(pool): State<PgPool>,
    mut request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let request_id = Uuid::new_v4();
    tracing::Span::current().record("request_id", request_id.to_string());
    let tenant_id = request
        .headers()
        .get("Tenant-ID")
        .ok_or_else(|| {
            tracing::error!("Missing tenant ID header");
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
    tracing::Span::current().record("tenant_id", &tenant_id);
    tenant::get_tenant_schema(&pool, &tenant_id)
        .await
        .map_err(|err| {
            tracing::error!("Failed to get tenant schema: {err}");
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid tenant header"})),
            )
        })?;
    request.extensions_mut().insert(RequestContext {
        tenant_id,
        request_id,
    });
    Ok(next.run(request).await)
}
