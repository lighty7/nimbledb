//! Storage layer — page layout, buffer pool, disk I/O, table heap.
//!
//! ## Architecture
//! ```text
//! DiskManager  →  BufferPool  →  Page
//! (raw file I/O)  (LRU cache)    (4KB unit)
//! ```
//!
//! ## Phase 1 TODOs
//! - [x] Implement DiskManager (open/read/write pages by page_id)
//! - [x] Implement Page (4KB fixed-size, header + slot array + data)
//! - [x] Implement BufferPool with LRU eviction
//! - [x] Pin/unpin pages, dirty tracking
//! - [x] TableHeap on top of the buffer pool
//! - [ ] Compaction of deleted tuple space (future)

pub mod buffer_pool;
pub mod disk_manager;
pub mod page;
pub mod table_heap;

use serde::{Deserialize, Serialize};

pub use page::{Page, PageError, PageId, PAGE_SIZE};
pub use table_heap::TableHeap;

/// Location of a single tuple within a table heap: page + slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordId {
    pub page_id: PageId,
    pub slot: u16,
}