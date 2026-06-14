use crate::config::AppConfig;
use sqlx::postgres::PgPool;

pub async fn create_pool(config: &AppConfig) -> Result<PgPool, anyhow::Error> {
    let pool = PgPool::connect(&config.database_url).await?;

    tracing::info!("Running database migrations...");
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("Database migrations complete.");

    Ok(pool)
}

pub async fn seed(pool: &PgPool) -> Result<(), anyhow::Error> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    if count.0 > 0 {
        tracing::info!("Database already has {} user(s), skipping seed.", count.0);
        return Ok(());
    }

    tracing::info!("Seeding database with default test user...");

    let password_hash = bcrypt::hash("password123", bcrypt::DEFAULT_COST)?;

    sqlx::query("INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3)")
        .bind("test")
        .bind("test@example.com")
        .bind(&password_hash)
        .execute(pool)
        .await?;

    tracing::info!("Seed complete. Created user: test / test@example.com / password123");

    Ok(())
}
