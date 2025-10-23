use super::app_metrics;
use super::db::{self, DbError};
use super::idempotency;
use super::models::{
    CreateItemRequest, CreatePurchaseRequest, CreateUserRequest, ErrorResponse, Item, Purchase,
    User,
};
use super::tenant;
use super::tenant_middleware;
use axum::{
    extract::{FromRef, FromRequest, FromRequestParts, Path, Request},
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use sqlx::{pool::PoolConnection, Acquire, PgPool, Postgres};
use uuid::Uuid;

pub struct RequestContext {
    pub conn: PoolConnection<Postgres>,
    pub tenant_id: String,
    pub request_id: Uuid,
    pub idempotency_key: Option<Uuid>,
}

impl std::fmt::Debug for RequestContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestContext")
            .field("tenant_id", &self.tenant_id)
            .field("request_id", &self.request_id)
            .field("idempotency_key", &self.idempotency_key)
            .field("conn", &"<PoolConnection>")
            .finish()
    }
}

impl<S> FromRequestParts<S> for RequestContext
where
    PgPool: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = (StatusCode, Json<ErrorResponse>);
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ctx = parts
            .extensions
            .get::<tenant_middleware::RequestContext>()
            .cloned()
            .ok_or_else(|| {
                tracing::error!("RequestContext not found in extensions");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse::new("Database connection error")),
                )
            })?;
        let mut conn = PgPool::from_ref(state).acquire().await.map_err(|err| {
            tracing::error!("Failed to acquire connection: {err}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Database connection error")),
            )
        })?;
        tenant::set_tenant_schema(&mut conn, &ctx.tenant_id)
            .await
            .map_err(|err| {
                tracing::error!("Failed to set tenant schema: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse::new("Database connection error")),
                )
            })?;
        tracing::info!(
            "Configured connection for tenant_id = {}, request_id = {}",
            ctx.tenant_id,
            ctx.request_id
        );
        Ok(RequestContext {
            conn,
            tenant_id: ctx.tenant_id,
            request_id: ctx.request_id,
            idempotency_key: ctx.idempotency_key,
        })
    }
}

pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = (StatusCode, Json<ErrorResponse>);

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(ValidatedJson(value)),
            Err(rejection) => {
                tracing::error!("Request validation failed: {}", rejection);
                Err((
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse::new("Invalid request body")),
                ))
            }
        }
    }
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn get_items(req: RequestContext) -> Result<Json<Vec<Item>>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    Ok(Json(db::get_items(req.conn).await?))
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn get_item(req: RequestContext, Path(id): Path<Uuid>) -> Result<Json<Item>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    Ok(Json(db::get_item_by_id(req.conn, id).await?))
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn get_users(req: RequestContext) -> Result<Json<Vec<User>>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    Ok(Json(db::get_users(req.conn).await?))
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn get_user(req: RequestContext, Path(id): Path<Uuid>) -> Result<Json<User>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    Ok(Json(db::get_user_by_id(req.conn, id).await?))
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn get_purchases(
    req: RequestContext,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<Purchase>>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    Ok(Json(db::get_user_purchases(req.conn, user_id).await?))
}

#[allow(clippy::too_many_lines)]
#[tracing::instrument(skip_all, fields(tenant_id, request_id, idempotency_key))]
pub async fn create_purchase(
    mut req: RequestContext,
    ValidatedJson(request): ValidatedJson<CreatePurchaseRequest>,
) -> Result<Json<Purchase>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    let idempotency_key = req.idempotency_key.ok_or_else(|| {
        tracing::error!("Idempotency-Key header required for create_purchase");
        AppError(DbError::Sqlx(sqlx::Error::Protocol(
            "Idempotency-Key required".into(),
        )))
    })?;
    tracing::Span::current().record("idempotency_key", idempotency_key.to_string());
    if let Some(cached) = idempotency::check_idempotency_key(&mut req.conn, idempotency_key)
        .await
        .map_err(DbError::Sqlx)?
    {
        app_metrics::record_idempotency_hit(&req.tenant_id);
        tracing::info!(
            "Returning cached response for idempotency key: {}",
            idempotency_key
        );
        return match u16::try_from(cached.status_code)
            .ok()
            .and_then(|code| StatusCode::from_u16(code).ok())
        {
            Some(StatusCode::OK) => {
                let purchase: Purchase =
                    serde_json::from_value(cached.response_body).map_err(|e| {
                        tracing::error!("Failed to deserialize cached response: {}", e);
                        DbError::Sqlx(sqlx::Error::Protocol("Invalid cached response".into()))
                    })?;
                Ok(Json(purchase))
            }
            Some(StatusCode::BAD_REQUEST) => {
                let error_type: String = serde_json::from_value(
                    cached
                        .response_body
                        .get("error_type")
                        .cloned()
                        .unwrap_or_default(),
                )
                .unwrap_or_default();
                match error_type.as_str() {
                    "InsufficientBalance" => Err(AppError(DbError::InsufficientBalance)),
                    "InsufficientStock" => Err(AppError(DbError::InsufficientStock)),
                    "InvalidQuantity" => Err(AppError(DbError::InvalidQuantity)),
                    _ => Err(AppError(DbError::Sqlx(sqlx::Error::Protocol(
                        "Unknown cached error".into(),
                    )))),
                }
            }
            Some(StatusCode::NOT_FOUND) => {
                let error_type: String = serde_json::from_value(
                    cached
                        .response_body
                        .get("error_type")
                        .cloned()
                        .unwrap_or_default(),
                )
                .unwrap_or_default();
                match error_type.as_str() {
                    "UserNotFound" => Err(AppError(DbError::UserNotFound)),
                    "ItemNotFound" => Err(AppError(DbError::ItemNotFound)),
                    _ => Err(AppError(DbError::Sqlx(sqlx::Error::Protocol(
                        "Unknown cached error".into(),
                    )))),
                }
            }
            None | Some(_) => Err(AppError(DbError::Sqlx(sqlx::Error::Protocol(
                "Invalid cached status".into(),
            )))),
        };
    }
    let mut tx = req.conn.begin().await.map_err(DbError::Sqlx)?;
    match db::create_purchase(&mut tx, request).await {
        Ok(result) => {
            tracing::info!("Purchase created: {:?}", result);
            app_metrics::record_purchase_transaction(&req.tenant_id, "success");
            let response_json = serde_json::to_value(&result).map_err(|e| {
                tracing::error!("Failed to serialize response: {}", e);
                DbError::Sqlx(sqlx::Error::Protocol("Failed to serialize response".into()))
            })?;
            idempotency::store_idempotency_record(
                &mut tx,
                idempotency_key,
                response_json,
                StatusCode::OK,
            )
            .await
            .map_err(DbError::Sqlx)?;
            tx.commit().await.map_err(DbError::Sqlx)?;
            Ok(Json(result))
        }
        Err(
            business_error @ (DbError::InsufficientBalance
            | DbError::InsufficientStock
            | DbError::InvalidQuantity
            | DbError::UserNotFound
            | DbError::ItemNotFound),
        ) => {
            let (status, error_type) = match &business_error {
                DbError::InsufficientBalance => (StatusCode::BAD_REQUEST, "InsufficientBalance"),
                DbError::InsufficientStock => (StatusCode::BAD_REQUEST, "InsufficientStock"),
                DbError::InvalidQuantity => (StatusCode::BAD_REQUEST, "InvalidQuantity"),
                DbError::UserNotFound => (StatusCode::NOT_FOUND, "UserNotFound"),
                DbError::ItemNotFound => (StatusCode::NOT_FOUND, "ItemNotFound"),
                DbError::Sqlx(_) => unreachable!(),
            };
            app_metrics::record_purchase_transaction(&req.tenant_id, "failed");
            let error_json = serde_json::json!({"error_type": error_type});
            idempotency::store_idempotency_record(&mut tx, idempotency_key, error_json, status)
                .await
                .map_err(DbError::Sqlx)?;
            tx.commit().await.map_err(DbError::Sqlx)?;
            Err(AppError(business_error))
        }
        Err(other_error) => Err(AppError(other_error)),
    }
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn create_user(
    req: RequestContext,
    ValidatedJson(request): ValidatedJson<CreateUserRequest>,
) -> Result<Json<User>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    tracing::info!(
        "Creating user: username={}, email={}",
        request.username,
        request.email
    );
    Ok(Json(db::create_user(req.conn, request).await?))
}

#[tracing::instrument(skip_all, fields(tenant_id, request_id))]
pub async fn create_item(
    req: RequestContext,
    ValidatedJson(request): ValidatedJson<CreateItemRequest>,
) -> Result<Json<Item>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    tracing::info!(
        "Creating item: name={}, price={}",
        request.name,
        request.price
    );
    Ok(Json(db::create_item(req.conn, request).await?))
}

pub struct AppError(DbError);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self.0 {
            DbError::UserNotFound => {
                tracing::error!("User not found");
                (StatusCode::NOT_FOUND, "User not found")
            }
            DbError::ItemNotFound => {
                tracing::error!("Item not found");
                (StatusCode::NOT_FOUND, "Item not found")
            }
            DbError::InsufficientBalance => {
                tracing::error!("Insufficient balance");
                (StatusCode::BAD_REQUEST, "Insufficient balance")
            }
            DbError::InsufficientStock => {
                tracing::error!("Insufficient stock");
                (StatusCode::BAD_REQUEST, "Insufficient stock")
            }
            DbError::InvalidQuantity => {
                tracing::error!("Invalid quantity");
                (StatusCode::BAD_REQUEST, "Invalid quantity")
            }
            DbError::Sqlx(e) => {
                tracing::error!("Database error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error")
            }
        };
        (status, Json(ErrorResponse::new(message))).into_response()
    }
}

impl From<DbError> for AppError {
    fn from(err: DbError) -> Self {
        AppError(err)
    }
}
