use crate::db::{self, DbError};
use crate::models::{
    CreateItemRequest, CreatePurchaseRequest, CreateUserRequest, ErrorResponse, Item, Purchase,
    User,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn get_items(State(pool): State<PgPool>) -> Result<Json<Vec<Item>>, AppError> {
    let items = db::get_items(&pool).await?;
    Ok(Json(items))
}

pub async fn get_item(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Item>, AppError> {
    let item = db::get_item_by_id(&pool, id).await?;
    Ok(Json(item))
}

pub async fn get_users(State(pool): State<PgPool>) -> Result<Json<Vec<User>>, AppError> {
    let users = db::get_users(&pool).await?;
    Ok(Json(users))
}

pub async fn get_user(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, AppError> {
    let user = db::get_user_by_id(&pool, id).await?;
    Ok(Json(user))
}

pub async fn get_purchases(
    State(pool): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<Purchase>>, AppError> {
    let purchases = db::get_user_purchases(&pool, user_id).await?;
    Ok(Json(purchases))
}

pub async fn create_purchase(
    State(pool): State<PgPool>,
    Json(request): Json<CreatePurchaseRequest>,
) -> Result<Json<Purchase>, AppError> {
    let purchase = db::create_purchase(&pool, request).await?;
    Ok(Json(purchase))
}

pub async fn create_user(
    State(pool): State<PgPool>,
    Json(request): Json<CreateUserRequest>,
) -> Result<Json<User>, AppError> {
    let user = db::create_user(&pool, request).await?;
    Ok(Json(user))
}

pub async fn create_item(
    State(pool): State<PgPool>,
    Json(request): Json<CreateItemRequest>,
) -> Result<Json<Item>, AppError> {
    let item = db::create_item(&pool, request).await?;
    Ok(Json(item))
}

pub struct AppError(DbError);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            DbError::UserNotFound => (StatusCode::NOT_FOUND, "User not found"),
            DbError::ItemNotFound => (StatusCode::NOT_FOUND, "Item not found"),
            DbError::InsufficientBalance => (StatusCode::BAD_REQUEST, "Insufficient balance"),
            DbError::InsufficientStock => (StatusCode::BAD_REQUEST, "Insufficient stock"),
            DbError::InvalidQuantity => (StatusCode::BAD_REQUEST, "Invalid quantity"),
            DbError::Sqlx(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
        };
        (status, Json(ErrorResponse::new(message))).into_response()
    }
}

impl From<DbError> for AppError {
    fn from(err: DbError) -> Self {
        AppError(err)
    }
}
