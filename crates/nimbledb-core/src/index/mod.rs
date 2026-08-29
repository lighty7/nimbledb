//! Index layer — B-Tree index implementation.
//!
//! ## Phase 1 TODOs
//! - [x] Error type defined
//! - [ ] B-Tree node (internal + leaf)
//! - [ ] insert(key, rid)
//! - [ ] search(key) -> Option<RecordId>
//! - [ ] range_scan(start, end) -> Vec<RecordId>
//! - [ ] delete(key)
//! - [ ] Persist B-Tree nodes as pages via BufferPool

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("constraint violation: duplicate key not allowed")]
    DuplicateKey,
}
