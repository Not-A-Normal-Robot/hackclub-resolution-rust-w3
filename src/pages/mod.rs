use askama::Template;
use sqlx::{Row, SqlitePool};

#[derive(Template)]
#[template(path = "index.html")]
pub struct HomePage {
    /// The number of defined words in the dictionary.
    defined: u64,
    /// The number of words in the dictionary.
    wordcount: u64,
}

impl HomePage {
    pub async fn get(db: &SqlitePool) -> Result<Self, sqlx::Error> {
        let wordcount = sqlx::query("SELECT COUNT(*) FROM dictionary")
            .fetch_one(db)
            .await?
            .get::<u64, _>(0);
        let defined = sqlx::query("SELECT COUNT(*) FROM dictionary WHERE definition IS NOT NULL")
            .fetch_one(db)
            .await?
            .get::<u64, _>(0);

        Ok(Self { defined, wordcount })
    }
}
