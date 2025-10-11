use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: Uuid,
    username: String,
    email: String,
    balance: Decimal,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Item {
    id: Uuid,
    name: String,
    description: Option<String>,
    price: Decimal,
    stock: i32,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Purchase {
    id: Uuid,
    user_id: Uuid,
    item_id: Uuid,
    quantity: i32,
    total_price: Decimal,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
struct CreatePurchaseRequest {
    user_id: Uuid,
    item_id: Uuid,
    quantity: i32,
}

#[derive(Debug, Serialize)]
struct CreateUserRequest {
    username: String,
    email: String,
    balance: Decimal,
}

#[derive(Debug, Serialize)]
struct CreateItemRequest {
    name: String,
    description: Option<String>,
    price: Decimal,
    stock: i32,
}

#[derive(Parser)]
#[command(name = "purchase-client")]
#[command(about = "A client for the purchase service", long_about = None)]
struct Cli {
    /// Server URL
    #[arg(short, long, default_value = "http://localhost:3000")]
    server: String,

    /// Tenant ID
    #[arg(short, long, default_value = "acme_corporation")]
    tenant: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new user
    CreateUser {
        /// Username
        username: String,
        /// Email
        email: String,
        /// Initial balance
        balance: Decimal,
    },
    /// Create a new item
    CreateItem {
        /// Item name
        name: String,
        /// Item description
        #[arg(short, long)]
        description: Option<String>,
        /// Item price
        price: Decimal,
        /// Initial stock
        stock: i32,
    },
    /// List all users
    ListUsers,
    /// List all items
    ListItems,
    /// Get user by ID
    GetUser {
        /// User ID
        id: Uuid,
    },
    /// Get user's purchases
    GetPurchases {
        /// User ID
        user_id: Uuid,
    },
    /// Make a purchase
    Purchase {
        /// User ID
        user_id: Uuid,
        /// Item ID
        item_id: Uuid,
        /// Quantity to purchase
        quantity: i32,
        /// Enable retry on failure (simulates the idempotency issue)
        #[arg(short, long, default_value = "false")]
        retry: bool,
        /// Number of retries
        #[arg(long, default_value = "3")]
        max_retries: u32,
    },
}

struct PurchaseClient {
    client: reqwest::Client,
    server_url: String,
    tenant_id: String,
}

impl PurchaseClient {
    fn new(server_url: String, tenant_id: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            server_url,
            tenant_id,
        }
    }

    async fn create_user(&self, request: CreateUserRequest) -> Result<User> {
        let url = format!("{}/users", self.server_url);
        let response = self
            .client
            .post(&url)
            .header("Tenant-ID", &self.tenant_id)
            .json(&request)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let user = response.json::<User>().await.context("Failed to parse response")?;
        Ok(user)
    }

    async fn create_item(&self, request: CreateItemRequest) -> Result<Item> {
        let url = format!("{}/items", self.server_url);
        let response = self
            .client
            .post(&url)
            .header("Tenant-ID", &self.tenant_id)
            .json(&request)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let item = response.json::<Item>().await.context("Failed to parse response")?;
        Ok(item)
    }

    async fn list_users(&self) -> Result<Vec<User>> {
        let url = format!("{}/users", self.server_url);
        let response = self
            .client
            .get(&url)
            .header("Tenant-ID", &self.tenant_id)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let users = response.json::<Vec<User>>().await.context("Failed to parse response")?;
        Ok(users)
    }

    async fn list_items(&self) -> Result<Vec<Item>> {
        let url = format!("{}/items", self.server_url);
        let response = self
            .client
            .get(&url)
            .header("Tenant-ID", &self.tenant_id)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let items = response.json::<Vec<Item>>().await.context("Failed to parse response")?;
        Ok(items)
    }

    async fn get_user(&self, id: Uuid) -> Result<User> {
        let url = format!("{}/users/{}", self.server_url, id);
        let response = self
            .client
            .get(&url)
            .header("Tenant-ID", &self.tenant_id)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let user = response.json::<User>().await.context("Failed to parse response")?;
        Ok(user)
    }

    async fn get_purchases(&self, user_id: Uuid) -> Result<Vec<Purchase>> {
        let url = format!("{}/purchases/{}", self.server_url, user_id);
        let response = self
            .client
            .get(&url)
            .header("Tenant-ID", &self.tenant_id)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let purchases = response
            .json::<Vec<Purchase>>()
            .await
            .context("Failed to parse response")?;
        Ok(purchases)
    }

    async fn create_purchase(&self, request: CreatePurchaseRequest, idempotency_key: Uuid) -> Result<Purchase> {
        let url = format!("{}/purchases", self.server_url);
        let response = self
            .client
            .post(&url)
            .header("Tenant-ID", &self.tenant_id)
            .header("Idempotency-Key", idempotency_key.to_string())
            .json(&request)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("Request failed with status {}: {}", status, body);
        }

        let purchase = response
            .json::<Purchase>()
            .await
            .context("Failed to parse response")?;
        Ok(purchase)
    }

    async fn create_purchase_with_retry(
        &self,
        request: CreatePurchaseRequest,
        max_retries: u32,
        idempotency_key: Uuid,
    ) -> Result<Purchase> {
        let mut attempts = 0;
        let mut last_error = None;
        println!("Using idempotency key: {}", idempotency_key);
        loop {
            attempts += 1;
            println!("Attempt {} of {}...", attempts, max_retries);

            match self.create_purchase(request.clone(), idempotency_key).await {
                Ok(purchase) => {
                    println!("✓ Purchase successful on attempt {}", attempts);
                    return Ok(purchase);
                }
                Err(e) => {
                    println!("✗ Purchase failed on attempt {}: {}", attempts, e);
                    last_error = Some(e);

                    if attempts >= max_retries {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("All retries failed")))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = PurchaseClient::new(cli.server, cli.tenant);

    match cli.command {
        Commands::CreateUser {
            username,
            email,
            balance,
        } => {
            let request = CreateUserRequest {
                username,
                email,
                balance,
            };
            let user = client.create_user(request).await?;
            println!("{}", serde_json::to_string_pretty(&user)?);
        }
        Commands::CreateItem {
            name,
            description,
            price,
            stock,
        } => {
            let request = CreateItemRequest {
                name,
                description,
                price,
                stock,
            };
            let item = client.create_item(request).await?;
            println!("{}", serde_json::to_string_pretty(&item)?);
        }
        Commands::ListUsers => {
            let users = client.list_users().await?;
            println!("{}", serde_json::to_string_pretty(&users)?);
        }
        Commands::ListItems => {
            let items = client.list_items().await?;
            println!("{}", serde_json::to_string_pretty(&items)?);
        }
        Commands::GetUser { id } => {
            let user = client.get_user(id).await?;
            println!("{}", serde_json::to_string_pretty(&user)?);
        }
        Commands::GetPurchases { user_id } => {
            let purchases = client.get_purchases(user_id).await?;
            println!("{}", serde_json::to_string_pretty(&purchases)?);
        }
        Commands::Purchase {
            user_id,
            item_id,
            quantity,
            retry,
            max_retries,
        } => {
            let request = CreatePurchaseRequest {
                user_id,
                item_id,
                quantity,
            };
            let idempotency_key = Uuid::new_v4();

            if retry {
                println!("Making purchase request...");
                println!("  User ID:  {}", user_id);
                println!("  Item ID:  {}", item_id);
                println!("  Quantity: {}", quantity);
                println!("  Retry:    {}", retry);
                println!();

                let purchase = client.create_purchase_with_retry(request, max_retries, idempotency_key).await?;
                println!("\nFinal purchase:");
                println!("{}", serde_json::to_string_pretty(&purchase)?);
            } else {
                let purchase = client.create_purchase(request, idempotency_key).await?;
                println!("{}", serde_json::to_string_pretty(&purchase)?);
            }
        }
    }

    Ok(())
}
