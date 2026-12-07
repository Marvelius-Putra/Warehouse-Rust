use std::env;
use std::time::Duration;
use anyhow::Context;
use sqlx::{Pool, Postgres};
use sqlx::postgres::PgPoolOptions;

pub type DbPool = Pool<Postgres>;

pub async fn init_db_pool() -> anyhow::Result<DbPool> {
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL")
        .context("DATABASE_URL must be set")?;

    let max_connections: u32 = env::var("DB_MAX_CONNECTION")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);

    let connect_timeout: u64 = env::var("DB_CONNECT_TIMEOUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);

    let idle_timeout_secs: u64 = env::var("DB_IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);

    let pool = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(connect_timeout))
        .idle_timeout(Duration::from_secs(idle_timeout_secs))
        .connect(&database_url)
        .await
        .with_context(|| format!("failed to connect to database url: {}", redacted(&database_url)))?;

    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
        .context("Ping database failed")?;

    Ok(pool)
}

fn redacted(raw_url: &str) -> String {
    match url::Url::parse(raw_url) {
        Ok(mut parsed) => {
            if parsed.password().is_some() {
                let _ = parsed.set_password(Some("***"));
            }
            parsed.to_string()
        }
        Err(_) => "<invalid-database-url>".to_string(),
    }
}