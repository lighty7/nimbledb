//! DiskManager — raw file I/O, reads and writes pages by page_id.
//!
//! ## Phase 1 TODOs
//! - [x] Open or create a database file
//! - [x] read_page(page_id) -> Page
//! - [x] write_page(page_id, page)
//! - [x] allocate_page() -> PageId
//! - [x] fsync for durability

use crate::storage::page::{Page, PageId, PAGE_SIZE};
use crate::DbError;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

// Page 0 is reserved for the catalog; data pages start at 1.
pub const FIRST_DATA_PAGE: PageId = 1;

pub struct DiskManager {
    file: File,
    path: PathBuf,
    next_page_id: PageId,
}

impl DiskManager {
    /// Open (creating if necessary) a database file.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, DbError> {
        let path = path.into();
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(&path)?;

        let file_len = file.metadata()?.len();
        // The next free page id is derived from the file size alone, so the
        // allocation counter never needs to be persisted. Page 0 is reserved
        // for the catalog, so data allocation always starts at or above 1.
        let next_page_id = ((file_len / PAGE_SIZE as u64) as PageId).max(FIRST_DATA_PAGE);

        let mut manager = Self {
            file,
            path,
            next_page_id,
        };
        // A fresh or same-size-not-multiple-of-page file gets trimmed/zero-filled
        // so every read is a full page.
        manager.ensure_aligned()?;
        Ok(manager)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Next page id that [`allocate_page`](Self::allocate_page) will hand out.
    pub fn next_page_id(&self) -> PageId {
        self.next_page_id
    }

    /// Allocate a fresh page id, extending the file reservation lazily on write.
    pub fn allocate_page(&mut self) -> Result<PageId, DbError> {
        let id = self.next_page_id;
        self.next_page_id += 1;
        Ok(id)
    }

    /// Read a page from disk, or a fresh empty page if the file is shorter.
    pub fn read_page(&mut self, page_id: PageId) -> Result<Page, DbError> {
        self.file.seek(SeekFrom::Start(page_id as u64 * PAGE_SIZE as u64))?;
        let mut bytes = [0u8; PAGE_SIZE];
        match self.file.read_exact(&mut bytes) {
            Ok(()) => Ok(Page::from_bytes(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(Page::new(page_id)),
            Err(e) => Err(e.into()),
        }
    }

    /// Write a full page to disk at its page id.
    pub fn write_page(&mut self, page: &Page) -> Result<(), DbError> {
        self.file
            .seek(SeekFrom::Start(page.id as u64 * PAGE_SIZE as u64))?;
        self.file.write_all(&page.data)?;
        Ok(())
    }

    /// Flush the file to stable storage.
    pub fn sync(&mut self) -> Result<(), DbError> {
        self.file.sync_all()?;
        Ok(())
    }

    fn ensure_aligned(&mut self) -> Result<(), DbError> {
        let len = self.file.metadata()?.len();
        let rem = len % PAGE_SIZE as u64;
        if rem != 0 {
            self.file.set_len(len + PAGE_SIZE as u64 - rem)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::page::PAGE_SIZE;

    #[test]
    fn open_creates_file_and_allocates_page_ids() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.ndb");
        let mut dm = DiskManager::open(&path).unwrap();
        assert_eq!(dm.next_page_id(), 1);
        let a = dm.allocate_page().unwrap();
        let b = dm.allocate_page().unwrap();
        assert_eq!((a, b), (1, 2));
    }

    #[test]
    fn page_id_derives_from_file_size_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.ndb");
        {
            let mut dm = DiskManager::open(&path).unwrap();
            let page = Page::new(dm.allocate_page().unwrap());
            dm.write_page(&page).unwrap();
            dm.allocate_page().unwrap(); // reserve id 3, never written
            dm.sync().unwrap();
        }
        {
            // file holds 2 pages after the write, so next free page is 2
            let dm = DiskManager::open(&path).unwrap();
            assert_eq!(dm.next_page_id(), 2);
        }
    }

    #[test]
    fn read_write_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.ndb");
        let mut dm = DiskManager::open(&path).unwrap();
        let id = dm.allocate_page().unwrap();
        let mut page = Page::new(id);
        page.insert_tuple(b"persist me").unwrap();
        dm.write_page(&page).unwrap();

        let read = dm.read_page(id).unwrap();
        assert_eq!(read.get_tuple(0).unwrap(), b"persist me");
    }

    #[test]
    fn reading_never_written_page_returns_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.ndb");
        let mut dm = DiskManager::open(&path).unwrap();
        let id = dm.allocate_page().unwrap();
        let page = dm.read_page(id).unwrap();
        assert_eq!(page.num_slots(), 0);
        assert_eq!(page.id, id);
    }

    #[test]
    fn file_size_stays_page_aligned() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.ndb");
        let mut dm = DiskManager::open(&path).unwrap();
        let id = dm.allocate_page().unwrap();
        dm.write_page(&Page::new(id)).unwrap();
        // Write one partial page worth of garbage then reopen
        std::fs::write(&path, [0u8; 100]).unwrap();
        let dm = DiskManager::open(&path).unwrap();
        assert_eq!(dm.next_page_id(), 1);
        assert_eq!(std::fs::metadata(&path).unwrap().len() % PAGE_SIZE as u64, 0);
    }
}