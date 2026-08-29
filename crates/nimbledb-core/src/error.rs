//! Shared error types for NimbleDB core.

use crate::index::IndexError;
use crate::storage::page::PageError;

/// Top-level error type covering the storage engine, catalog, and index layers.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Page(#[from] PageError),

    #[error(transparent)]
    Bincode(#[from] bincode::Error),

    #[error("buffer pool has no available frame (capacity {0})")]
    NoFreeFrame(usize),

    #[error("table not found: {0}")]
    TableNotFound(String),

    #[error("table already exists: {0}")]
    TableAlreadyExists(String),

    #[error("index not found: {0}")]
    IndexNotFound(String),

    #[error("index already exists: {0}")]
    IndexAlreadyExists(String),

    #[error("catalog too large to persist in a single page ({0} bytes)")]
    CatalogTooLarge(usize),

    #[error(transparent)]
    Index(#[from] IndexError),
}