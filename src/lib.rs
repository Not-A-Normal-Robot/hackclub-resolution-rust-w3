use core::fmt::Display;

use log::error;
use sqlx::{Row, SqlitePool};
use thiserror::Error;

pub mod consts;
pub mod db;
pub mod pages;

#[derive(Debug, Error)]
pub enum FatalError {
    #[error(
        "No specified DB location (have you initialized the .env or environment variables correctly?)"
    )]
    NoDbLocation(#[from] dotenvy::Error),
    #[error("DB location is non-UTF-8")]
    DbLocationNonUtf8,
    #[error("SQLx error")]
    SqlxError(#[from] sqlx::Error),
    #[error("I/O error")]
    IoError(#[from] std::io::Error),
}

pub enum WordInvalidReason<'a> {
    InternalError,
    /// Attempt to define a non-word
    InvalidDefinedWord {
        word: &'a str,
    },
    /// Attempt to define using a non-word
    InvalidDefinitionWord {
        word_number: usize,
        word: &'a str,
    },
    /// Defined-word char count and definition word count don't match
    DefinitionLengthMismatch {
        definition_words: usize,
        word_chars: usize,
    },
    /// Defined-word starting char and definition character don't match
    DefinitionLetterMismatch {
        /// Word or letter index
        index: usize,
        expected: Option<char>,
        found: Option<char>,
    },
}

impl Display for WordInvalidReason<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InternalError => write!(f, "An internal server error occurred."),
            Self::InvalidDefinedWord { word } => {
                write!(f, "'{word}' isn't a valid word to be defined.")
            }
            Self::InvalidDefinitionWord { word_number, word } => write!(
                f,
                "You have '{word}' in your definition (word #{}), but that's not a valid word.",
                word_number + 1
            ),
            Self::DefinitionLengthMismatch {
                definition_words,
                word_chars,
            } => write!(
                f,
                "You tried to define a word with {word_chars} character(s), but your definition has {definition_words} words instead of {word_chars}."
            ),
            Self::DefinitionLetterMismatch {
                index,
                expected,
                found,
            } => write!(
                f,
                "Word #{} in your definition should start with {}, but it starts with {}",
                index + 1,
                expected.map_or(String::from("<nothing>"), |c| c.to_string()),
                found.map_or(String::from("<nothing>"), |c| c.to_string())
            ),
        }
    }
}

pub async fn check_word_validity<'a>(
    word: &'a str,
    definition: &'a str,
    db: &SqlitePool,
) -> Result<(), WordInvalidReason<'a>> {
    // Defined word should exist
    let result = sqlx::query("SELECT EXISTS(SELECT 1 FROM dictionary WHERE word = $1 LIMIT 1);")
        .bind(word)
        .fetch_one(db)
        .await;

    let row = match result {
        Ok(r) => r,
        Err(e) => {
            error!("DB query error while checking validity of word {word}: {e}");
            return Err(WordInvalidReason::InternalError);
        }
    };

    match row.try_get(0) {
        Ok(true) => (),
        Ok(false) => return Err(WordInvalidReason::InvalidDefinedWord { word }),
        Err(e) => {
            error!("Row extract error while checking validity of word {word}: {e}");
            return Err(WordInvalidReason::InternalError);
        }
    }

    // Every definition's starting words must match the letters in the defined word
    let word_chars = word.chars().count();
    let definition_words = definition.split(' ').count();

    if word_chars != definition_words {
        return Err(WordInvalidReason::DefinitionLengthMismatch {
            definition_words,
            word_chars,
        });
    }

    let mut word_chars = word.chars();
    for (index, definition_word) in definition.split(' ').enumerate() {
        let expected = word_chars.next();
        let first_char = definition_word.chars().next();
        if first_char != expected {
            return Err(WordInvalidReason::DefinitionLetterMismatch {
                index,
                expected,
                found: first_char,
            });
        }
    }

    // All definition words must be valid words
    for (index, definition_word) in definition.split(' ').enumerate() {
        let result =
            sqlx::query("SELECT EXISTS(SELECT 1 FROM dictionary WHERE word = $1 LIMIT 1);")
                .bind(definition_word)
                .fetch_one(db)
                .await;

        let row = match result {
            Ok(r) => r,
            Err(e) => {
                error!(
                    "DB query error while checking validity of definition word {definition_word}: {e}"
                );
                return Err(WordInvalidReason::InternalError);
            }
        };

        match row.try_get(0) {
            Ok(true) => (),
            Ok(false) => {
                return Err(WordInvalidReason::InvalidDefinitionWord {
                    word_number: index,
                    word: definition_word,
                });
            }
            Err(e) => {
                error!(
                    "Row extract error while checking validity of definition word {definition_word}: {e}"
                );
                return Err(WordInvalidReason::InternalError);
            }
        }
    }

    Ok(())
}
