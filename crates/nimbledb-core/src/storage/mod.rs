//! Storage layer — page layout, buffer pool, disk I/O.
//!
//! ## Architecture
//! ```text
//! DiskManager  →  BufferPool  →  Page
//! (raw file I/O)  (LRU cache)    (4KB unit)
//! ```
//!
//! ## Phase 1 TODOs
//! - [ ] Implement DiskManager (open/read/write pages by page_id)
//! - [ ] Implement Page (4KB fixed-size, header + slot array + data)
//! - [ ] Implement BufferPool with LRU eviction
//! - [ ] Pin/unpin pages, dirty tracking

pub mod buffer_pool;
pub mod disk_manager;
pub mod page;
