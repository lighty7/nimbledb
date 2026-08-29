//! SQL Parser — wraps sqlparser-rs, produces an AST.
//!
//! ## Phase 1 TODOs
//! - [ ] parse(sql: &str) -> Result<Vec<Statement>>
//! - [ ] Support: CREATE TABLE, INSERT INTO, SELECT, DROP TABLE
//!
//! ## Phase 2 TODOs
//! - [ ] Support: JOIN, GROUP BY, HAVING, aggregate functions
//!
//! ## Phase 3 TODOs
//! - [ ] Support: BEGIN, COMMIT, ROLLBACK, constraint DDL
//!
//! ## Phase 4 TODOs
//! - [ ] Support: subqueries (correlated + non-correlated)

pub use sqlparser::ast::Statement;
use sqlparser::dialect::GenericDialect;
use sqlparser::parser::Parser;

pub fn parse(sql: &str) -> Result<Vec<Statement>, sqlparser::parser::ParserError> {
    let dialect = GenericDialect {};
    Parser::parse_sql(&dialect, sql)
}
