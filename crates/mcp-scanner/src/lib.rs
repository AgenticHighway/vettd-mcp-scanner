//! `mcp-scanner` — stub scanner engine for the MCP adapter template.
//!
//! ## Contract
//!
//! This crate performs **no filesystem I/O, no network access, and no stdout/stderr
//! output**. All inputs are pre-loaded by the caller. The scanner engine is
//! a stub — replace [`scan_asset`] with your real implementation.
//!
//! ## Entry point
//!
//! ```ignore
//! use mcp_scanner::{scan_asset, ScanResult};
//! use std::collections::HashMap;
//!
//! let text_files: HashMap<String, String> = /* caller loads from disk or zip */;
//! let all_paths: Vec<String>              = /* all paths including binaries */;
//!
//! let result: ScanResult = scan_asset(&text_files, &all_paths);
//! ```
//!
//! See [`scan_asset`] for full documentation.

pub mod consts;

mod finding;
mod result;
mod scanner;

pub use finding::{Finding, FindingCategory, Intent, Severity};
pub use result::ScanResult;
pub use scanner::scan_asset;
