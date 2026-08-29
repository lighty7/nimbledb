//! Fixed-size page — the atomic unit of storage.
//!
//! Layout:
//! ```text
//! [ PageHeader 24B | SlotArray → | ← free space ← | Tuples ]
//! ```
//!
//! - `PageHeader`: page_id (4B) + next_page_id (4B) + lsn (8B) + num_slots (2B)
//!   + free_space_offset (2B) + reserved (4B)
//! - `SlotArray`: one `(offset, length)` pair per tuple (4B each), packed from the
//!   start of the page after the header
//! - Tuples: variable-length byte slices, packed from the end of the page downward
//!
//! The page is a raw `[u8; PAGE_SIZE]` buffer; the header and slot array are
//! encoded into its low bytes and tuples into its high bytes. Every page is
//! therefore a fully serialized, self-contained 4KB blob that can be written to
//! disk (or read back) as-is via [`Page::to_bytes`] / [`Page::from_bytes`].
//!
//! ## Phase 1 notes
//! - `next_page_id` links pages into chains (table heap pages, catalog pages).
//!   `0` means "no next page".
//! - Deletes mark the slot as empty and compact the slot array downward; the
//!   tuple bytes themselves are not reclaimed yet (compaction is a future step).
//! - Stored tuple lengths are `u16`, so a single tuple cannot exceed 65535 bytes;
//!   the 4KB page cap is enforced first.

pub const PAGE_SIZE: usize = 4096;

/// Size of the fixed page header in bytes.
pub const HEADER_SIZE: usize = 24;

/// Size of a single slot entry (`offset` 2B + `length` 2B) in bytes.
pub const SLOT_SIZE: usize = 4;

/// Sentinel meaning "no next page" in a page chain.
pub const NO_NEXT_PAGE: PageId = 0;

pub type PageId = u32;

/// Fixed-size page header, stored in the first [`HEADER_SIZE`] bytes of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageHeader {
    pub page_id: PageId,
    pub next_page_id: PageId,
    pub lsn: u64,
    pub num_slots: u16,
    pub free_space_offset: u16,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PageError {
    #[error("tuple of {0} bytes cannot fit on a page")]
    TupleTooLarge(usize),
    #[error("page is full: insert would need {0} bytes of free space")]
    PageFull(usize),
    #[error("slot {0} is out of bounds")]
    SlotOutOfBounds(u16),
    #[error("slot {0} is empty or deleted")]
    SlotEmpty(u16),
    #[error("page data is corrupt")]
    CorruptPage,
}

pub struct Page {
    pub id: PageId,
    pub data: [u8; PAGE_SIZE],
}

impl Page {
    pub fn new(id: PageId) -> Self {
        let mut page = Self {
            id,
            data: [0u8; PAGE_SIZE],
        };
        page.write_header(&PageHeader {
            page_id: id,
            next_page_id: NO_NEXT_PAGE,
            lsn: 0,
            num_slots: 0,
            free_space_offset: PAGE_SIZE as u16,
        });
        page
    }

    /// Rebuild a page from a raw 4KB buffer previously returned by [`Page::to_bytes`].
    pub fn from_bytes(bytes: [u8; PAGE_SIZE]) -> Self {
        let page_id = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        Self { id: page_id, data: bytes }
    }

    /// The raw 4KB representation of this page, ready to write to disk.
    pub fn to_bytes(&self) -> [u8; PAGE_SIZE] {
        self.data
    }

    pub fn header(&self) -> PageHeader {
        self.read_header()
    }

    pub fn lsn(&self) -> u64 {
        self.read_header().lsn
    }

    pub fn set_lsn(&mut self, lsn: u64) {
        let mut header = self.read_header();
        header.lsn = lsn;
        self.write_header(&header);
    }

    /// Page linked after this one in its chain; [`NO_NEXT_PAGE`] when none.
    pub fn next_page_id(&self) -> PageId {
        self.read_header().next_page_id
    }

    pub fn set_next_page(&mut self, page_id: PageId) {
        let mut header = self.read_header();
        header.next_page_id = page_id;
        self.write_header(&header);
    }

    /// Number of live slots currently holding tuples.
    pub fn num_slots(&self) -> u16 {
        self.read_header().num_slots
    }

    /// Logical free space: bytes available between the slot array and the tuples.
    pub fn free_space(&self) -> usize {
        let header = self.read_header();
        header.free_space_offset as usize - self.slot_array_end()
    }

    /// Bytes used by live tuples and the slot array (excludes header overhead).
    pub fn used_space(&self) -> usize {
        PAGE_SIZE - self.read_header().free_space_offset as usize
    }

    /// Insert a tuple, returning its slot index on success.
    pub fn insert_tuple(&mut self, tuple: &[u8]) -> Result<u16, PageError> {
        if tuple.len() + SLOT_SIZE > PAGE_SIZE - HEADER_SIZE {
            return Err(PageError::TupleTooLarge(tuple.len()));
        }

        let mut header = self.read_header();
        let slots_end = self.slot_array_end();
        let offset = header.free_space_offset as usize - tuple.len();
        if offset < slots_end {
            return Err(PageError::PageFull(tuple.len() + SLOT_SIZE));
        }

        self.data[offset..offset + tuple.len()].copy_from_slice(tuple);

        let slot_index = header.num_slots;
        let slot_offset = HEADER_SIZE + slot_index as usize * SLOT_SIZE;
        self.data[slot_offset..slot_offset + 2].copy_from_slice(&(offset as u16).to_le_bytes());
        self.data[slot_offset + 2..slot_offset + 4]
            .copy_from_slice(&(tuple.len() as u16).to_le_bytes());

        header.num_slots += 1;
        header.free_space_offset = offset as u16;
        self.write_header(&header);

        Ok(slot_index)
    }

    /// Read back a tuple by slot index.
    pub fn get_tuple(&self, slot: u16) -> Result<&[u8], PageError> {
        let header = self.read_header();
        if slot >= header.num_slots {
            return Err(PageError::SlotOutOfBounds(slot));
        }

        let slot_offset = HEADER_SIZE + slot as usize * SLOT_SIZE;
        let offset = u16::from_le_bytes([self.data[slot_offset], self.data[slot_offset + 1]]) as usize;
        let len = usize::from_le_bytes([
            self.data[slot_offset + 2],
            self.data[slot_offset + 3],
            0,
            0,
            0,
            0,
            0,
            0,
        ]);
        if len == 0 {
            return Err(PageError::SlotEmpty(slot));
        }

        self.data
            .get(offset..offset + len)
            .ok_or(PageError::CorruptPage)
    }

    /// Delete a tuple by slot index, compacting the slot array downward.
    pub fn delete_tuple(&mut self, slot: u16) -> Result<(), PageError> {
        let mut header = self.read_header();
        if slot >= header.num_slots {
            return Err(PageError::SlotOutOfBounds(slot));
        }

        let slot_offset = HEADER_SIZE + slot as usize * SLOT_SIZE;
        for i in slot as usize + 1..header.num_slots as usize {
            let from = HEADER_SIZE + i * SLOT_SIZE;
            self.data.copy_within(from..from + SLOT_SIZE, HEADER_SIZE + (i - 1) * SLOT_SIZE);
        }

        let last = HEADER_SIZE + (header.num_slots as usize - 1) * SLOT_SIZE;
        self.data[last..last + SLOT_SIZE].fill(0);

        header.num_slots -= 1;
        self.write_header(&header);
        Ok(())
    }

    fn slot_array_end(&self) -> usize {
        HEADER_SIZE + self.read_header().num_slots as usize * SLOT_SIZE
    }

    fn read_header(&self) -> PageHeader {
        PageHeader {
            page_id: u32::from_le_bytes(self.data[0..4].try_into().unwrap()),
            next_page_id: u32::from_le_bytes(self.data[4..8].try_into().unwrap()),
            lsn: u64::from_le_bytes(self.data[8..16].try_into().unwrap()),
            num_slots: u16::from_le_bytes(self.data[16..18].try_into().unwrap()),
            free_space_offset: u16::from_le_bytes(self.data[18..20].try_into().unwrap()),
        }
    }

    fn write_header(&mut self, header: &PageHeader) {
        self.data[0..4].copy_from_slice(&header.page_id.to_le_bytes());
        self.data[4..8].copy_from_slice(&header.next_page_id.to_le_bytes());
        self.data[8..16].copy_from_slice(&header.lsn.to_le_bytes());
        self.data[16..18].copy_from_slice(&header.num_slots.to_le_bytes());
        self.data[18..20].copy_from_slice(&header.free_space_offset.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_page_has_empty_header() {
        let page = Page::new(7);
        assert_eq!(page.id, 7);
        let header = page.header();
        assert_eq!(header.page_id, 7);
        assert_eq!(header.next_page_id, NO_NEXT_PAGE);
        assert_eq!(header.lsn, 0);
        assert_eq!(header.num_slots, 0);
        assert_eq!(header.free_space_offset, PAGE_SIZE as u16);
        assert_eq!(page.free_space(), PAGE_SIZE - HEADER_SIZE);
    }

    #[test]
    fn next_page_link_persists() {
        let mut page = Page::new(1);
        page.set_next_page(5);
        assert_eq!(page.next_page_id(), 5);
        assert_eq!(Page::from_bytes(page.to_bytes()).next_page_id(), 5);
    }

    #[test]
    fn insert_and_get_roundtrip() {
        let mut page = Page::new(1);
        let tuple = b"hello world";
        let slot = page.insert_tuple(tuple).unwrap();
        assert_eq!(page.get_tuple(slot).unwrap(), tuple);
    }

    #[test]
    fn insert_multiple_tuples_assigns_consecutive_slots() {
        let mut page = Page::new(1);
        let tuples: [&[u8]; 3] = [b"a", b"bb", b"ccc"];
        let mut slots = Vec::new();
        for tuple in tuples {
            slots.push(page.insert_tuple(tuple).unwrap());
        }
        assert_eq!(slots, vec![0, 1, 2]);
        assert_eq!(page.num_slots(), 3);
        for (i, tuple) in tuples.iter().enumerate() {
            assert_eq!(page.get_tuple(i as u16).unwrap(), *tuple);
        }
    }

    #[test]
    fn free_space_tracks_inserts() {
        let mut page = Page::new(1);
        let before = page.free_space();
        page.insert_tuple(b"12345").unwrap();
        assert_eq!(before - page.free_space(), 5 + SLOT_SIZE);
    }

    #[test]
    fn get_out_of_bounds_slot_errors() {
        let page = Page::new(1);
        assert_eq!(page.get_tuple(0), Err(PageError::SlotOutOfBounds(0)));
    }

    #[test]
    fn delete_tuple_compacts_slot_array() {
        let mut page = Page::new(1);
        page.insert_tuple(b"first").unwrap();
        page.insert_tuple(b"second").unwrap();
        page.insert_tuple(b"third").unwrap();
        page.delete_tuple(1).unwrap();
        assert_eq!(page.num_slots(), 2);
        assert_eq!(page.get_tuple(0).unwrap(), b"first");
        assert_eq!(page.get_tuple(1).unwrap(), b"third");
        assert_eq!(page.get_tuple(2), Err(PageError::SlotOutOfBounds(2)));
    }

    #[test]
    fn delete_out_of_bounds_slot_errors() {
        let mut page = Page::new(1);
        assert_eq!(page.delete_tuple(0), Err(PageError::SlotOutOfBounds(0)));
        page.insert_tuple(b"x").unwrap();
        assert_eq!(page.delete_tuple(1), Err(PageError::SlotOutOfBounds(1)));
    }

    #[test]
    fn tuple_larger_than_page_refused() {
        let mut page = Page::new(1);
        let huge = vec![0u8; PAGE_SIZE];
        assert_eq!(page.insert_tuple(&huge), Err(PageError::TupleTooLarge(huge.len())));
    }

    #[test]
    fn page_rejects_insert_when_full() {
        let mut page = Page::new(1);
        let tuple = b"12345";
        while page.insert_tuple(tuple).is_ok() {}
        assert!(matches!(page.insert_tuple(tuple), Err(PageError::PageFull(_))));
    }

    #[test]
    fn set_lsn_updates_header() {
        let mut page = Page::new(1);
        page.insert_tuple(b"x").unwrap();
        page.set_lsn(99);
        assert_eq!(page.lsn(), 99);
        assert_eq!(Page::from_bytes(page.to_bytes()).lsn(), 99);
    }

    #[test]
    fn serialize_and_load_roundtrip() {
        let mut page = Page::new(42);
        page.insert_tuple(b"alpha").unwrap();
        page.insert_tuple(b"beta").unwrap();
        let bytes = page.to_bytes();
        let loaded = Page::from_bytes(bytes);
        assert_eq!(loaded.id, 42);
        assert_eq!(loaded.get_tuple(0).unwrap(), b"alpha");
        assert_eq!(loaded.get_tuple(1).unwrap(), b"beta");
    }
}