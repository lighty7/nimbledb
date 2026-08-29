# Storage Engine Design

## Components

### DiskManager
- Manages a single `.ndb` file
- Reads and writes 4KB pages by `PageId`
- Tracks next available `PageId`

### Page (4KB)
- Fixed-size unit of storage
- Contains a header, slot array, and tuple data
- Never partially written (always flush full 4KB)

### BufferPool
- Fixed-size pool of in-memory page frames
- LRU eviction when pool is full
- Pin/unpin counting — pinned pages are never evicted
- Dirty tracking — only flushed pages are written to disk

### B-Tree Index
- Balanced tree over `(key, RecordId)` pairs
- Internal nodes: separator keys + child pointers (PageIds)
- Leaf nodes: key-RecordId pairs + sibling pointer for range scans
- All nodes are pages managed by the BufferPool

## Phase 1 Implementation Order

1. `Page` struct and serialization
2. `DiskManager` (open file, read_page, write_page)
3. `BufferPool` (fetch, new_page, unpin, flush)
4. `TableHeap` (insert_tuple, seq_scan, delete_tuple)
5. `BTree` (insert, point_lookup, range_scan)
6. `Catalog` (create_table, get_table, persist)