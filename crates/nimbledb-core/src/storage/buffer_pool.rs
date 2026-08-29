//! BufferPool — in-memory LRU page cache on top of DiskManager.
//!
//! ## Phase 1 TODOs
//! - [ ] Fixed-size frame pool
//! - [ ] LRU eviction policy
//! - [ ] fetch_page(page_id) — load from disk if not in pool
//! - [ ] new_page() — allocate and pin a fresh page
//! - [ ] unpin_page(page_id, is_dirty)
//! - [ ] flush_page / flush_all

pub struct BufferPool {
    pub capacity: usize,
}

impl BufferPool {
    pub fn new(capacity: usize) -> Self {
        Self { capacity }
    }
}
