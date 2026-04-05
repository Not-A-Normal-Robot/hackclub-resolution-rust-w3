use askama::Template;
use serde_derive::Deserialize;
use sqlx::{Row, SqlitePool, prelude::FromRow};

use crate::consts::WORDS_PER_PAGE;

/// A trait for a template whose data can be gotten solely from DB
pub trait FetchableTemplate: Template + Sized {
    #[expect(async_fn_in_trait)]
    async fn get(db: &SqlitePool) -> Result<Self, sqlx::Error>;
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct HomePage {
    /// The number of defined words in the dictionary.
    defined: u64,
    /// The number of words in the dictionary.
    wordcount: u64,
}

impl FetchableTemplate for HomePage {
    async fn get(db: &SqlitePool) -> Result<Self, sqlx::Error> {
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

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub offset: u64,
}

#[derive(FromRow)]
struct DictionaryEntry {
    word: String,
    definition: Option<String>,
}

#[derive(Template)]
#[template(path = "list.html")]
pub struct ListPage {
    dictionary: Box<[DictionaryEntry]>,
    offset: u64,
    /// Total count of words
    total_count: u64,
}

impl ListPage {
    pub async fn get(db: &SqlitePool, offset: u64) -> Result<Self, sqlx::Error> {
        let dictionary: Box<[DictionaryEntry]> =
            sqlx::query_as("SELECT word, definition FROM dictionary LIMIT $1 OFFSET $2")
                .bind(WORDS_PER_PAGE)
                .bind(offset.min(i64::MAX as u64) as i64)
                .fetch_all(db)
                .await?
                .into_boxed_slice();

        let total_count = sqlx::query("SELECT COUNT(*) FROM dictionary")
            .fetch_one(db)
            .await?
            .get::<u64, _>(0);

        Ok(Self {
            dictionary,
            offset,
            total_count,
        })
    }
}

#[derive(FromRow)]
struct DefinedDictionaryEntry {
    word: String,
    definition: String,
}

#[derive(Template)]
#[template(path = "list_defined.html")]
pub struct DefinedListPage {
    dictionary: Box<[DefinedDictionaryEntry]>,
    offset: u64,
    /// Total count of defined words
    total_count: u64,
}

impl DefinedListPage {
    pub async fn get(db: &SqlitePool, offset: u64) -> Result<Self, sqlx::Error> {
        let dictionary: Box<[DefinedDictionaryEntry]> = sqlx::query_as(
            "SELECT word, definition FROM dictionary WHERE definition IS NOT NULL LIMIT $1 OFFSET $2",
        )
        .bind(WORDS_PER_PAGE)
        .bind(offset.min(i64::MAX as u64) as i64)
        .fetch_all(db)
        .await?
        .into_boxed_slice();

        let total_count =
            sqlx::query("SELECT COUNT(*) FROM dictionary WHERE definition IS NOT NULL")
                .fetch_one(db)
                .await?
                .get::<u64, _>(0);

        Ok(Self {
            dictionary,
            offset,
            total_count,
        })
    }
}

#[derive(FromRow)]
struct UndefinedDictionaryEntry {
    word: String,
}

#[derive(Template)]
#[template(path = "list_undefined.html")]
pub struct UndefinedListPage {
    dictionary: Box<[UndefinedDictionaryEntry]>,
    offset: u64,
    /// Total count of defined words
    total_count: u64,
}

impl UndefinedListPage {
    pub async fn get(db: &SqlitePool, offset: u64) -> Result<Self, sqlx::Error> {
        let dictionary: Box<[UndefinedDictionaryEntry]> = sqlx::query_as(
            "SELECT word FROM dictionary WHERE definition IS NULL LIMIT $1 OFFSET $2",
        )
        .bind(WORDS_PER_PAGE)
        .bind(offset.min(i64::MAX as u64) as i64)
        .fetch_all(db)
        .await?
        .into_boxed_slice();

        let total_count = sqlx::query("SELECT COUNT(*) FROM dictionary WHERE definition IS NULL")
            .fetch_one(db)
            .await?
            .get::<u64, _>(0);

        Ok(Self {
            dictionary,
            offset,
            total_count,
        })
    }
}

#[derive(Template)]
#[template(path = "word.html")]
pub struct WordPage {
    word: String,
    definition: Option<String>,
    /// Whether or not this word is in the database.
    valid_word: bool,
}

impl WordPage {
    pub async fn get(db: &SqlitePool, word: &str) -> Result<Self, sqlx::Error> {
        let definition: Option<Option<String>> =
            sqlx::query("SELECT definition FROM dictionary WHERE word = $1")
                .bind(word)
                .fetch_optional(db)
                .await?
                .map(|r| r.get(0));

        let valid_word = definition.is_some();

        let definition = definition.flatten();

        Ok(Self {
            word: word.into(),
            definition,
            valid_word,
        })
    }
}

#[derive(Template)]
#[template(path = "define_fail.html")]
pub struct DefineFail {
    pub word: String,
    pub definition: String,
    pub reason: String,
}

#[derive(Template)]
#[template(path = "search.html")]
pub struct SearchPage<'a> {
    query: &'a str,
    dictionary: Box<[DictionaryEntry]>,
    total_count: u64,
    /// Is the search query a valid word?
    query_valid: bool,
    offset: u64,
}

impl<'a> SearchPage<'a> {
    pub async fn get(db: &SqlitePool, query: &'a str, offset: u64) -> Result<Self, sqlx::Error> {
        let query_percent = format!("%{query}%");
        let total_count = sqlx::query("SELECT COUNT(*) FROM dictionary WHERE word LIKE $1;")
            .bind(&query_percent)
            .fetch_one(db)
            .await?
            .get::<i64, _>(0) as u64;

        let dictionary = sqlx::query_as::<_, DictionaryEntry>(
            "SELECT word, definition FROM dictionary WHERE word LIKE $1 ORDER BY length(word) ASC, word ASC LIMIT $2 OFFSET $3;",
        )
        .bind(&query_percent)
        .bind(WORDS_PER_PAGE)
        .bind(offset as i64)
        .fetch_all(db)
        .await?
        .into_boxed_slice();

        let query_valid =
            sqlx::query("SELECT EXISTS(SELECT 1 FROM dictionary WHERE word LIKE $1);")
                .bind(query_percent)
                .fetch_one(db)
                .await?
                .get::<bool, _>(0);

        Ok(Self {
            dictionary,
            offset,
            query,
            total_count,
            query_valid,
        })
    }
}
