# Transaction Model (Phase 3)

## ACID Guarantees

- **Atomicity** — all or nothing; WAL undo on abort
- **Consistency** — constraints enforced at commit time
- **Isolation** — MVCC; concurrent readers don't block writers
- **Durability** — WAL fsync before commit acknowledgment

## Write-Ahead Log (WAL)

Every modification is logged before it is applied to the data page.

WAL record types:
- `BEGIN(txn_id)`
- `INSERT(txn_id, table_id, page_id, slot, data)`
- `UPDATE(txn_id, table_id, page_id, slot, old_data, new_data)`
- `DELETE(txn_id, table_id, page_id, slot)`
- `COMMIT(txn_id)`
- `ABORT(txn_id)`

## Crash Recovery (ARIES-inspired)
1. **Analysis pass** — find last checkpoint, determine active txns
2. **Redo pass** — replay all log records from checkpoint
3. **Undo pass** — rollback all uncommitted txns

## MVCC
- Each row version carries a `created_txn_id` and `deleted_txn_id`
- A reader sees a row if `created_txn_id <= reader_snapshot` and `deleted_txn_id > reader_snapshot`
- Writers create new versions; old versions are garbage collected