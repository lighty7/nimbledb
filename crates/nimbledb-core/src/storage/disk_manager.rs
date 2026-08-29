//! DiskManager — raw file I/O, reads and writes pages by page_id.
//!
//! ## Phase 1 TODOs
//! - [ ] Open or create a database file
//! - [ ] read_page(page_id) -> Page
//! - [ ] write_page(page_id, page)
//! - [ ] allocate_page() -> PageId
//! - [ ] fsync for durability

use std::path::PathBuf;

pub struct DiskManager {
    pub db_path: PathBuf,
}

impl DiskManager {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            db_path: path.into(),
        }
    }
}
