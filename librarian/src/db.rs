use anyhow::{Context, Result};
use chrono::NaiveDate;
use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

pub async fn init_pool(db_url: &str) -> Result<Pool<Postgres>> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(db_url)
        .await
        .context("Failed to connect to Postgres")?;

    Ok(pool)
}

pub async fn run_migrations(pool: &Pool<Postgres>) -> Result<()> {
    // This embeds the migrations from the folder into the binary
    // and runs them if they haven't been applied yet.
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("Failed to run migrations")?;

    Ok(())
}

pub async fn paper_exists(pool: &Pool<Postgres>, id: &str) -> Result<bool> {
    let exists = sqlx::query!("SELECT id FROM papers WHERE id = $1", id)
        .fetch_optional(pool)
        .await?;
    Ok(exists.is_some())
}

pub async fn insert_paper(
    pool: &Pool<Postgres>,
    id: &str,
    title: &str,
    summary: &str,
    published_date: NaiveDate,
    pdf_url: &str,
    category: &str,
) -> Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO papers (id, title, summary, published_date, pdf_url, primary_category, downloaded)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
        id, title, summary, published_date, pdf_url, category, true
    )
    .execute(pool)
    .await?;

    Ok(())
}
