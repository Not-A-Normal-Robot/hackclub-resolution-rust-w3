use thiserror::Error;

pub mod consts;
pub mod db;
pub mod pages;

#[derive(Debug, Error)]
pub enum FatalError {
    #[error("No data directory")]
    NoDataDirectory,
    #[error("DB location is non-UTF-8")]
    DbLocationNonUtf8,
    #[error("SQLx error")]
    SqlxError(#[from] sqlx::Error),
    #[error("I/O error")]
    IoError(#[from] std::io::Error),
}
