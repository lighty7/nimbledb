//! NimbleDB Core — storage engine, catalog, WAL, index layer.
//!
//! # Modules
//! - [`storage`] — page management, buffer pool, disk I/O
//! - [`catalog`] — schema definitions, table metadata
//! - [`wal`] — write-ahead log for crash recovery
//! - [`index`] — B-Tree index implementation
//! - [`types`] — core data types used across crates

pub mod catalog;
pub mod error;
pub mod index;
pub mod storage;
pub mod types;
pub mod wal;

pub use error::DbError;
pub use storage::page::{Page, PageError, PageId, PAGE_SIZE};
pub use types::{DataType, Value};
