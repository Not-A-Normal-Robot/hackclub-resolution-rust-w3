use crate::{
    FatalError,
    consts::{SAVE_DB_PATH_ENV_VAR, WORDLIST},
};
use log::{info, warn};
use sqlx::{Row, SqlitePool};

static INIT_QUERIES: [&str; 4] = [
    "CREATE TABLE IF NOT EXISTS dictionary (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        word TEXT UNIQUE NOT NULL,
        definition TEXT
    ) STRICT",
    "CREATE UNIQUE INDEX IF NOT EXISTS dictidx
        ON dictionary(word)",
    "CREATE UNIQUE INDEX IF NOT EXISTS definedidx
        ON dictionary(word)
        WHERE definition IS NOT NULL",
    "CREATE UNIQUE INDEX IF NOT EXISTS undefinedidx
        ON dictionary(word)
        WHERE definition IS NOT NULL",
];

/// Gets the initialized DB pool.
///
/// # Initialized
/// You may assume the returned DB pool is fully initialized,
/// with all the indices created and tables fully seeded.
pub async fn get_db_pool() -> Result<SqlitePool, FatalError> {
    if let Err(e) = dotenvy::dotenv()
        && cfg!(debug_assertions)
    {
        warn!("Couldn't load .env file: {e}");
    }

    let db_path = dotenvy::var(SAVE_DB_PATH_ENV_VAR)?;
    let url = format!("sqlite:{db_path}?mode=rwc");

    let pool = SqlitePool::connect(&url).await?;

    info!("Connected to DB pool");

    for (index, query) in INIT_QUERIES.iter().enumerate() {
        info!("DB init: {index}/{} queries", INIT_QUERIES.len());
        sqlx::query(query).persistent(false).execute(&pool).await?;
    }

    info!("DB init: Done");

    seed_dictionary(&pool).await?;

    Ok(pool)
}

async fn seed_dictionary(pool: &SqlitePool) -> Result<(), FatalError> {
    let lines = WORDLIST.lines().count();

    if cfg!(debug_assertions) {
        let count = sqlx::query("SELECT COUNT(*) FROM dictionary")
            .fetch_one(pool)
            .await?
            .get::<i64, _>(0) as u64;

        if count == lines as u64 {
            info!("DB seeding skipped since line and column counts match");
            return Ok(());
        } else {
            info!("DB seeding not skipped: db has {count} rows but word list has {lines} words");
        }
    }

    let mut trans = pool.begin().await?;

    for (index, word) in WORDLIST.lines().enumerate() {
        if index.is_multiple_of(1000) {
            info!("DB seed: {index}/{lines}");
        }

        sqlx::query("INSERT OR IGNORE INTO dictionary(word, definition) VALUES ($1, NULL)")
            .bind(word)
            .execute(&mut *trans)
            .await?;
    }

    info!("DB seed: Committing...");
    trans.commit().await?;
    info!("DB seed: Done");

    Ok(())
}
