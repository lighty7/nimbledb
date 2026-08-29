//! Catalog — schema, table definitions, column metadata, index registry.
//!
//! ## Phase 1 TODOs
//! - [x] TableSchema: table name, columns, primary key
//! - [x] ColumnDef: name, data type, nullable, default
//! - [x] Catalog: create_table, drop_table, get_table, list_tables
//! - [x] Persist catalog to page 0 (single-page; chaining is future work)
//!
//! The catalog lives in memory for the lifetime of a session and is persisted
//! to page 0 as a single bincode blob on demand. Deleted tables leave their
//! heap pages orphaned (a page reclamation pass is future work).

pub mod schema;

use crate::error::DbError;
use crate::storage::buffer_pool::BufferPool;
use crate::storage::page::{Page, PageId, HEADER_SIZE, NO_NEXT_PAGE, PAGE_SIZE, SLOT_SIZE};
use schema::TableSchema;
use serde::{Deserialize, Serialize};

/// Page 0 is reserved for the catalog.
pub const CATALOG_ROOT: PageId = 0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub table_id: u32,
    pub schema: TableSchema,
    pub heap_root: PageId,
}

pub struct Catalog {
    tables: Vec<TableInfo>,
    next_table_id: u32,
}

impl Catalog {
    /// Load the catalog from page 0, or start empty on a fresh database.
    pub fn load(pool: &mut BufferPool) -> Result<Self, DbError> {
        let mut catalog = Self {
            tables: Vec::new(),
            next_table_id: 1,
        };

        let guard = pool.get_page(CATALOG_ROOT)?;
        if guard.num_slots() > 0 {
            let bytes = guard.get_tuple(0)?.to_vec();
            let (tables, next_table_id): (Vec<TableInfo>, u32) = bincode::deserialize(&bytes)?;
            catalog.tables = tables;
            catalog.next_table_id = next_table_id;
        }
        Ok(catalog)
    }

    /// Serialize the catalog back to page 0. Must fit in one page.
    pub fn persist(&self, pool: &mut BufferPool) -> Result<(), DbError> {
        let data = bincode::serialize(&(&self.tables, self.next_table_id))?;
        if data.len() + SLOT_SIZE > PAGE_SIZE - HEADER_SIZE {
            return Err(DbError::CatalogTooLarge(data.len()));
        }

        let mut guard = pool.get_page(CATALOG_ROOT)?;
        *guard = Page::new(CATALOG_ROOT);
        guard.insert_tuple(&data)?;
        guard.mark_dirty();
        Ok(())
    }

    pub fn tables(&self) -> &[TableInfo] {
        &self.tables
    }

    pub fn get_table(&self, name: &str) -> Option<&TableInfo> {
        self.tables.iter().find(|t| t.schema.name == name)
    }

    pub fn get_table_mut(&mut self, name: &str) -> Option<&mut TableInfo> {
        self.tables.iter_mut().find(|t| t.schema.name == name)
    }

    pub fn create_table(&mut self, schema: TableSchema) -> Result<(), DbError> {
        if self.tables.iter().any(|t| t.schema.name == schema.name) {
            return Err(DbError::TableAlreadyExists(schema.name.clone()));
        }
        let table_id = self.next_table_id;
        self.next_table_id += 1;
        self.tables.push(TableInfo {
            table_id,
            schema,
            heap_root: NO_NEXT_PAGE,
        });
        Ok(())
    }

    pub fn drop_table(&mut self, name: &str) -> Result<(), DbError> {
        let idx = self
            .tables
            .iter()
            .position(|t| t.schema.name == name)
            .ok_or_else(|| DbError::TableNotFound(name.to_string()))?;
        self.tables.remove(idx);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::buffer_pool::BufferPool;
    use crate::storage::disk_manager::DiskManager;
    use crate::types::DataType;

    fn table_schema(name: &str, ncols: usize) -> TableSchema {
        let columns = (0..ncols)
            .map(|i| schema::ColumnDef {
                name: format!("col{i}"),
                data_type: DataType::Integer,
                nullable: true,
                primary_key: false,
                unique: false,
            })
            .collect();
        TableSchema::new(name, columns)
    }

    #[test]
    fn create_get_drop_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db.ndb");
        let mut pool = BufferPool::new(8, DiskManager::open(&path).unwrap());

        let mut catalog = Catalog::load(&mut pool).unwrap();
        assert!(catalog.tables().is_empty());
        catalog.create_table(table_schema("users", 2)).unwrap();
        assert!(matches!(
            catalog.create_table(table_schema("users", 1)),
            Err(DbError::TableAlreadyExists(_))
        ));
        assert_eq!(catalog.get_table("users").unwrap().table_id, 1);
        catalog.drop_table("missing").unwrap_err();
        catalog.persist(&mut pool).unwrap();
        drop(catalog);

        let mut pool2 = BufferPool::new(8, DiskManager::open(&path).unwrap());
        let mut catalog2 = Catalog::load(&mut pool2).unwrap();
        assert_eq!(catalog2.tables().len(), 1);
        assert_eq!(catalog2.get_table("users").unwrap().schema.columns.len(), 2);

        catalog2.drop_table("users").unwrap();
        assert!(catalog2.tables().is_empty());
    }

    #[test]
    fn empty_database_reloads_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db.ndb");
        let mut pool = BufferPool::new(8, DiskManager::open(&path).unwrap());
        let catalog = Catalog::load(&mut pool).unwrap();
        assert!(catalog.tables().is_empty());
    }

    #[test]
    fn dropped_table_not_visible() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db.ndb");
        let mut pool = BufferPool::new(8, DiskManager::open(&path).unwrap());
        let mut catalog = Catalog::load(&mut pool).unwrap();
        catalog.create_table(table_schema("temp", 1)).unwrap();
        assert!(catalog.get_table("temp").is_some());
        catalog.drop_table("temp").unwrap();
        assert!(catalog.get_table("temp").is_none());
    }
}