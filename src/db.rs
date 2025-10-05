use crate::models::{
    CreateItemRequest, CreatePurchaseRequest, CreateUserRequest, Item, Purchase, User,
};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("User not found")]
    UserNotFound,
    #[error("Item not found")]
    ItemNotFound,
    #[error("Insufficient balance")]
    InsufficientBalance,
    #[error("Insufficient stock")]
    InsufficientStock,
    #[error("Invalid quantity")]
    InvalidQuantity,
}

pub async fn get_items(pool: &PgPool) -> Result<Vec<Item>, DbError> {
    let items = sqlx::query_as::<_, Item>("SELECT * FROM items ORDER BY created_at DESC")
        .fetch_all(pool)
        .await?;
    Ok(items)
}

pub async fn get_item_by_id(pool: &PgPool, id: Uuid) -> Result<Item, DbError> {
    let item = sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(DbError::ItemNotFound)?;
    Ok(item)
}

pub async fn create_user(pool: &PgPool, request: CreateUserRequest) -> Result<User, DbError> {
    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, email, balance) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(request.username)
    .bind(request.email)
    .bind(request.balance)
    .fetch_one(pool)
    .await?;
    Ok(user)
}

pub async fn create_item(pool: &PgPool, request: CreateItemRequest) -> Result<Item, DbError> {
    let item = sqlx::query_as::<_, Item>(
        "INSERT INTO items (name, description, price, stock) VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(request.name)
    .bind(request.description)
    .bind(request.price)
    .bind(request.stock)
    .fetch_one(pool)
    .await?;
    Ok(item)
}

pub async fn get_users(pool: &PgPool) -> Result<Vec<User>, DbError> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(pool)
        .await?;
    Ok(users)
}

pub async fn get_user_by_id(pool: &PgPool, id: Uuid) -> Result<User, DbError> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(DbError::UserNotFound)?;
    Ok(user)
}

pub async fn get_user_purchases(pool: &PgPool, user_id: Uuid) -> Result<Vec<Purchase>, DbError> {
    let purchases = sqlx::query_as::<_, Purchase>(
        "SELECT * FROM purchases WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(purchases)
}

pub async fn create_purchase(
    pool: &PgPool,
    request: CreatePurchaseRequest,
) -> Result<Purchase, DbError> {
    if request.quantity <= 0 {
        return Err(DbError::InvalidQuantity);
    }
    let mut tx = pool.begin().await?;
    let user = get_user_by_id_tx(&mut tx, request.user_id).await?;
    let item = get_item_by_id_tx(&mut tx, request.item_id).await?;
    let total_price = item.price * rust_decimal::Decimal::from(request.quantity);
    if user.balance < total_price {
        return Err(DbError::InsufficientBalance);
    }
    if item.stock < request.quantity {
        return Err(DbError::InsufficientStock);
    }
    sqlx::query("UPDATE users SET balance = balance - $1 WHERE id = $2")
        .bind(total_price)
        .bind(request.user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE items SET stock = stock - $1 WHERE id = $2")
        .bind(request.quantity)
        .bind(request.item_id)
        .execute(&mut *tx)
        .await?;
    let purchase = sqlx::query_as::<_, Purchase>(
        "INSERT INTO purchases (user_id, item_id, quantity, total_price) VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(request.user_id)
    .bind(request.item_id)
    .bind(request.quantity)
    .bind(total_price)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(purchase)
}

async fn get_user_by_id_tx(tx: &mut Transaction<'_, Postgres>, id: Uuid) -> Result<User, DbError> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(DbError::UserNotFound)?;
    Ok(user)
}

async fn get_item_by_id_tx(tx: &mut Transaction<'_, Postgres>, id: Uuid) -> Result<Item, DbError> {
    let item = sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(DbError::ItemNotFound)?;
    Ok(item)
}
