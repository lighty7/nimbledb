//! Fixed-size page — the atomic unit of storage.
//!
//! Layout:
//! ```text
//! [ PageHeader (32 bytes) | SlotArray | → free space ← | Tuples ]
//! ```
//!
//! ## Phase 1 TODOs
//! - [ ] Define PageHeader struct (page_id, lsn, num_slots, free_space_offset)
//! - [ ] Implement slot array (offset + length per tuple)
//! - [ ] insert_tuple, delete_tuple, get_tuple
//! - [ ] Serialization to/from [u8; PAGE_SIZE]

pub const PAGE_SIZE: usize = 4096;

pub type PageId = u32;

pub struct Page {
    pub id: PageId,
    pub data: [u8; PAGE_SIZE],
}

impl Page {
    pub fn new(id: PageId) -> Self {
        Self {
            id,
            data: [0u8; PAGE_SIZE],
        }
    }
}
