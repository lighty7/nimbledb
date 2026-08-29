//! Catalog — schema, table definitions, column metadata, index registry.
//!
//! ## Phase 1 TODOs
//! - [ ] TableSchema: table name, columns, primary key
//! - [ ] ColumnDef: name, data type, nullable, default
//! - [ ] Catalog: create_table, drop_table, get_table, list_tables
//! - [ ] Persist catalog to a reserved page range on disk

pub mod schema;
