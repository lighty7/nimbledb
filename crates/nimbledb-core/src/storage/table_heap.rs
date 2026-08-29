//! TableHeap — a table stored as a chain of pages over the buffer pool.
//!
//! Rows are bincode-serialized `Vec<Value>` blobs stored as page tuples.
//! Pages are linked together via the header `next_page_id` field, which lets a
//! table grow beyond a single 4KB page. The first page id of the chain (the
//! heap root) is owned by the catalog.

use crate::error::DbError;
use crate::storage::buffer_pool::BufferPool;
use crate::storage::page::NO_NEXT_PAGE;
use crate::storage::RecordId;
use crate::types::{Row, Value};

pub struct TableHeap<'p> {
    pool: &'p mut BufferPool,
    heap_root: crate::storage::page::PageId,
}

impl<'p> TableHeap<'p> {
    /// Create a heap rooted at `heap_root` ([`NO_NEXT_PAGE`] for an empty table).
    pub fn new(pool: &'p mut BufferPool, heap_root: crate::storage::page::PageId) -> Self {
        Self { pool, heap_root }
    }

    /// First page of the table chain, or [`NO_NEXT_PAGE`] when empty.
    pub fn root(&self) -> crate::storage::page::PageId {
        self.heap_root
    }

    /// Append a row to the heap, spilling onto a fresh linked page when full.
    pub fn insert_row(&mut self, values: &[Value]) -> Result<RecordId, DbError> {
        let encoded = bincode::serialize(values)?;

        if self.heap_root == NO_NEXT_PAGE {
            let mut guard = self.pool.new_page()?;
            let page_id = guard.id;
            let slot = guard.insert_tuple(&encoded)?;
            guard.mark_dirty();
            self.heap_root = page_id;
            return Ok(RecordId { page_id, slot });
        }

        let mut page_id = self.heap_root;
        let mut tail_id = NO_NEXT_PAGE;
        loop {
            let mut guard = self.pool.get_page(page_id)?;
            tail_id = page_id;
            if guard.free_space() >= encoded.len() {
                let slot = guard.insert_tuple(&encoded)?;
                guard.mark_dirty();
                return Ok(RecordId { page_id, slot });
            }
            let next = guard.next_page_id();
            drop(guard);
            if next == NO_NEXT_PAGE {
                break;
            }
            page_id = next;
        }

        let mut new_guard = self.pool.new_page()?;
        let new_id = new_guard.id;
        let slot = new_guard.insert_tuple(&encoded)?;
        new_guard.mark_dirty();
        drop(new_guard);

        let mut tail = self.pool.get_page(tail_id)?;
        tail.set_next_page(new_id);
        tail.mark_dirty();

        Ok(RecordId { page_id: new_id, slot })
    }

    /// All rows in the chain, in insertion order.
    pub fn scan(&mut self) -> Result<Vec<Row>, DbError> {
        let mut rows = Vec::new();
        let mut page_id = self.heap_root;

        while page_id != NO_NEXT_PAGE {
            let guard = self.pool.get_page(page_id)?;
            let mut tuples: Vec<Vec<u8>> = Vec::with_capacity(guard.num_slots() as usize);
            for slot in 0..guard.num_slots() {
                tuples.push(guard.get_tuple(slot)?.to_vec());
            }
            let next = guard.next_page_id();
            drop(guard);

            for tuple in tuples {
                rows.push(bincode::deserialize(&tuple)?);
            }
            page_id = next;
        }
        Ok(rows)
    }

    /// Delete the row at `rid`, leaving a tombstone slot in the page.
    pub fn delete_row(&mut self, rid: RecordId) -> Result<(), DbError> {
        let mut guard = self.pool.get_page(rid.page_id)?;
        guard.delete_tuple(rid.slot)?;
        guard.mark_dirty();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::buffer_pool::BufferPool;
    use crate::storage::disk_manager::DiskManager;
    use crate::storage::page::PageId;

    fn open_pool(path: &std::path::Path, capacity: usize) -> BufferPool {
        BufferPool::new(capacity, DiskManager::open(path).unwrap())
    }

    #[test]
    fn insert_and_scan_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let mut pool = open_pool(&dir.path().join("t.ndb"), 8);
        let root = {
            let mut heap = TableHeap::new(&mut pool, NO_NEXT_PAGE);
            heap.insert_row(&[Value::Integer(1), Value::Text("alice".into())])
                .unwrap();
            heap.insert_row(&[Value::Integer(2), Value::Text("bob".into())])
                .unwrap();
            heap.root()
        };
        assert_ne!(root, NO_NEXT_PAGE);

        let mut heap = TableHeap::new(&mut pool, root);
        let rows = heap.scan().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], vec![Value::Integer(1), Value::Text("alice".into())]);
        assert_eq!(rows[1], vec![Value::Integer(2), Value::Text("bob".into())]);
    }

    #[test]
    fn large_rows_spill_into_linked_pages() {
        let dir = tempfile::tempdir().unwrap();
        let mut pool = open_pool(&dir.path().join("t.ndb"), 8);
        let big = Value::Text("x".repeat(3000));
        let root = {
            let mut heap = TableHeap::new(&mut pool, NO_NEXT_PAGE);
            for i in 0..4 {
                heap.insert_row(&[Value::Integer(i), big.clone()]).unwrap();
            }
            heap.root()
        };

        // ~4058 usable bytes per page, so two 3KB rows per page → 2 pages.
        let mut page_count = 0;
        let mut page_id = root;
        while page_id != NO_NEXT_PAGE {
            page_count += 1;
            let guard = pool.get_page(page_id).unwrap();
            let next = guard.next_page_id();
            drop(guard);
            page_id = next;
        }
        assert_eq!(page_count, 2);

        let mut heap = TableHeap::new(&mut pool, root);
        let rows = heap.scan().unwrap();
        assert_eq!(rows.len(), 4);
    }

    #[test]
    fn delete_row_removes_slot() {
        let dir = tempfile::tempdir().unwrap();
        let mut pool = open_pool(&dir.path().join("t.ndb"), 8);
        let (rid, root) = {
            let mut heap = TableHeap::new(&mut pool, NO_NEXT_PAGE);
            heap.insert_row(&[Value::Integer(1)]).unwrap();
            let rid = heap.insert_row(&[Value::Integer(2)]).unwrap();
            (rid, heap.root())
        };
        {
            let mut heap = TableHeap::new(&mut pool, root);
            heap.delete_row(rid).unwrap();
        }
        let mut heap = TableHeap::new(&mut pool, root);
        let rows = heap.scan().unwrap();
        assert_eq!(rows, vec![vec![Value::Integer(1)]]);
    }

    #[test]
    fn empty_heap_scans_to_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut pool = open_pool(&dir.path().join("t.ndb"), 8);
        let mut heap = TableHeap::new(&mut pool, NO_NEXT_PAGE);
        assert!(heap.scan().unwrap().is_empty());
    }
}