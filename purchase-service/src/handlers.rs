use super::db::{self, DbError};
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
    pub idempotency_key: Uuid,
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

#[tracing::instrument(skip_all, fields(tenant_id, request_id, idempotency_key))]
pub async fn create_purchase(
    mut req: RequestContext,
    ValidatedJson(request): ValidatedJson<CreatePurchaseRequest>,
) -> Result<Json<Purchase>, AppError> {
    tracing::Span::current().record("tenant_id", req.tenant_id.as_str());
    tracing::Span::current().record("request_id", req.request_id.to_string());
    tracing::Span::current().record("idempotency_key", req.idempotency_key.to_string());
    let mut tx = req.conn.begin().await.map_err(DbError::Sqlx)?;
    let result = db::create_purchase(&mut tx, request).await?;
    tracing::info!("{result:?}");
    tx.commit().await.map_err(DbError::Sqlx)?;
    Ok(Json(result))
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
