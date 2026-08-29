//! NimbleDB SQL Layer.
//!
//! Pipeline: SQL string → Parser → AST → Binder → Logical Plan
//!           → Optimizer → Physical Plan → Executor → Results
//!
//! ## Modules
//! - [`parser`] — tokenize + parse SQL string into AST (uses sqlparser-rs)
//! - [`binder`] — resolve names against catalog, type-check
//! - [`planner`] — convert AST to logical query plan
//! - [`optimizer`] — rewrite and cost-estimate logical plan
//! - [`executor`] — execute physical plan, return rows

pub mod binder;
pub mod executor;
pub mod optimizer;
pub mod parser;
pub mod planner;
