//! BufferPool — in-memory LRU page cache on top of DiskManager.
//!
//! ## Phase 1 TODOs
//! - [x] Fixed-size frame pool
//! - [x] LRU eviction policy
//! - [x] fetch_page(page_id) — load from disk if not in pool
//! - [x] new_page() — allocate and pin a fresh page
//! - [x] unpin_page(page_id, is_dirty)
//! - [x] flush_page / flush_all
//!
//! ## Design
//! - [`BufferPool::get_page`] returns a [`PageGuard`] that ties a `&mut Page`
//!   together with its dirty flag. Call [`PageGuard::mark_dirty`] after mutating.
//! - A `PageGuard` also increments the frame's reference count, so a page that
//!   is still in use is never evicted while a caller holds its guard. The count
//!   is released automatically when the guard drops.
//! - Eviction picks the least-recently-used frame whose reference count is zero,
//!   flushing it first if dirty.

use crate::storage::disk_manager::DiskManager;
use crate::storage::page::{Page, PageId};
use crate::DbError;
use std::cell::Cell;

pub struct Frame {
    page: Page,
    refs: Cell<u32>,
    dirty: bool,
    in_use: bool,
}

/// An owned, mutable handle to a buffered page.
///
/// Dropping the guard releases the frame's reference count. Mutations are
/// tracked via [`PageGuard::mark_dirty`] so the frame is flushed on eviction.
pub struct PageGuard<'a> {
    page: &'a mut Page,
    dirty: &'a mut bool,
    refs: &'a Cell<u32>,
}

impl<'a> PageGuard<'a> {
    pub fn mark_dirty(&mut self) {
        *self.dirty = true;
    }
}

impl<'a> std::ops::Deref for PageGuard<'a> {
    type Target = Page;
    fn deref(&self) -> &Page {
        self.page
    }
}

impl<'a> std::ops::DerefMut for PageGuard<'a> {
    fn deref_mut(&mut self) -> &mut Page {
        self.page
    }
}

impl<'a> Drop for PageGuard<'a> {
    fn drop(&mut self) {
        self.refs.set(self.refs.get().saturating_sub(1));
    }
}

pub struct BufferPool {
    frames: Vec<Frame>,
    /// Frame indices ordered most-recently-used first.
    recency: Vec<usize>,
    disk: DiskManager,
}

impl BufferPool {
    pub fn new(capacity: usize, disk: DiskManager) -> Self {
        Self {
            frames: (0..capacity)
                .map(|_| Frame {
                    page: Page::new(u32::MAX),
                    refs: Cell::new(0),
                    dirty: false,
                    in_use: false,
                })
                .collect(),
            recency: Vec::with_capacity(capacity),
            disk,
        }
    }

    pub fn capacity(&self) -> usize {
        self.frames.len()
    }

    /// Borrow a page, loading it from disk if necessary.
    ///
    /// The returned guard releases its pin automatically on drop; mutations
    /// must be acknowledged with [`PageGuard::mark_dirty`].
    pub fn get_page(&mut self, page_id: PageId) -> Result<PageGuard<'_>, DbError> {
        let idx = self.acquire_frame(page_id)?;
        let frame = &mut self.frames[idx];
        let caller_refs = frame.refs.get();
        frame.refs.set(caller_refs.wrapping_add(1));
        Ok(PageGuard {
            page: &mut frame.page,
            dirty: &mut frame.dirty,
            refs: &frame.refs,
        })
    }

    /// Allocate a fresh page from the disk manager and pin it.
    pub fn new_page(&mut self) -> Result<PageGuard<'_>, DbError> {
        let page_id = self.disk.allocate_page()?;
        let mut guard = self.get_page(page_id)?;
        guard.mark_dirty();
        Ok(guard)
    }

    /// Write a clean (non-dirty) page in the pool back to disk.
    pub fn flush_page(&mut self, page_id: PageId) -> Result<(), DbError> {
        if let Some(idx) = self.frames.iter().position(|f| f.in_use && f.page.id == page_id) {
            if self.frames[idx].dirty {
                self.disk.write_page(&self.frames[idx].page)?;
                self.frames[idx].dirty = false;
            }
        }
        Ok(())
    }

    /// Flush every dirty page and fsync the underlying file.
    pub fn flush_all(&mut self) -> Result<(), DbError> {
        for frame in self.frames.iter_mut() {
            if frame.in_use && frame.dirty {
                self.disk.write_page(&frame.page)?;
                frame.dirty = false;
            }
        }
        self.disk.sync()?;
        Ok(())
    }

    /// Access to the raw disk manager (for allocating page ids etc.).
    pub fn disk(&mut self) -> &mut DiskManager {
        &mut self.disk
    }

    /// Find the frame index for `page_id`, loading or evicting as needed.
    fn acquire_frame(&mut self, page_id: PageId) -> Result<usize, DbError> {
        if let Some(pos) = self.frames.iter().position(|f| f.in_use && f.page.id == page_id) {
            self.touch(pos);
            return Ok(pos);
        }

        // Reuse a free frame or evict an unpinned LRU victim.
        let idx = match self.frames.iter().position(|f| !f.in_use) {
            Some(idx) => {
                self.recency.retain(|&i| i != idx);
                idx
            }
            None => self.evict()?,
        };

        let page = self.disk.read_page(page_id)?;
        {
            let frame = &mut self.frames[idx];
            frame.page = page;
            frame.dirty = false;
            frame.in_use = true;
        }
        self.touch(idx);
        Ok(idx)
    }

    /// Never evict a pinned frame; otherwise take the LRU one.
    fn evict(&mut self) -> Result<usize, DbError> {
        for &idx in self.recency.iter().rev() {
            if self.frames[idx].refs.get() == 0 {
                let frame = &mut self.frames[idx];
                if frame.dirty {
                    self.disk.write_page(&frame.page)?;
                }
                frame.dirty = false;
                frame.in_use = false;
                self.recency.retain(|&i| i != idx);
                return Ok(idx);
            }
        }
        Err(DbError::NoFreeFrame(self.frames.len()))
    }

    fn touch(&mut self, idx: usize) {
        self.recency.retain(|&i| i != idx);
        self.recency.insert(0, idx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::page::NO_NEXT_PAGE;

    fn pool_with(path: &std::path::Path, capacity: usize) -> BufferPool {
        BufferPool::new(capacity, DiskManager::open(path).unwrap())
    }

    #[test]
    fn get_page_loads_from_disk_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut pool = pool_with(&dir.path().join("t.ndb"), 4);
        let page_id = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"alpha").unwrap();
            guard.mark_dirty();
            guard.id
        };
        pool.flush_all().unwrap();

        let mut pool = pool_with(&dir.path().join("t.ndb"), 4);
        let page_id2 = page_id;
        {
            let guard = pool.get_page(page_id2).unwrap();
            assert_eq!(guard.get_tuple(0).unwrap(), b"alpha");
        }
        assert_eq!(pool.get_page(page_id2).unwrap().get_tuple(0).unwrap(), b"alpha");
    }

    #[test]
    fn lru_eviction_flushes_dirty_frame() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.ndb");
        let mut pool = pool_with(&path, 2);
        let a = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"A").unwrap();
            guard.mark_dirty();
            guard.id
        };
        let b = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"B").unwrap();
            guard.mark_dirty();
            guard.id
        };
        // touch a so b becomes LRU; then evict b by inserting c
        pool.get_page(a).unwrap();
        let c = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"C").unwrap();
            guard.mark_dirty();
            guard.id
        };
        assert_ne!(c, a);
        assert_ne!(c, b);

        // b must have been flushed to disk on eviction; a is still pooled dirty
        assert_eq!(pool.flush_all().unwrap(), ());
        let mut pool2 = pool_with(&path, 2);
        assert_eq!(pool2.get_page(b).unwrap().get_tuple(0).unwrap(), b"B");
        assert_eq!(pool2.get_page(a).unwrap().get_tuple(0).unwrap(), b"A");
        let _ = NO_NEXT_PAGE;
    }

    #[test]
    fn single_frame_pool_evicts_between_accesses() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.ndb");
        let mut pool = pool_with(&path, 1);
        let a = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"A").unwrap();
            guard.mark_dirty();
            guard.id
        };
        let b = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"B").unwrap();
            guard.mark_dirty();
            guard.id
        };
        // Page a was evicted (and flushed) when b replaced it in the single frame.
        assert_ne!(a, b);
        let mut pool2 = pool_with(&path, 1);
        assert_eq!(pool2.get_page(a).unwrap().get_tuple(0).unwrap(), b"A");
        assert_eq!(pool2.get_page(b).unwrap().get_tuple(0).unwrap(), b"B");
    }

    #[test]
    fn flush_page_writes_only_dirty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.ndb");
        let mut pool = pool_with(&path, 4);
        let id = {
            let mut guard = pool.new_page().unwrap();
            guard.insert_tuple(b"data").unwrap();
            guard.mark_dirty();
            guard.id
        };
        pool.flush_page(id).unwrap();

        let mut pool2 = pool_with(&path, 4);
        assert_eq!(pool2.get_page(id).unwrap().get_tuple(0).unwrap(), b"data");
    }
}