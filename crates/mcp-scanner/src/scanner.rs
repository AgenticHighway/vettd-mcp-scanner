//! Scanner engine entry point.
//!
//! **NOTE:** This is a placeholder implementation for the MCP scanner adapter
//! template. The real scanning logic is not included — replace the body of
//! [`scan_asset`] with your implementation and remove this comment.
//!
//! ## Contract (must match existing callers)
//!
//! - No filesystem I/O, no network access, no stdout/stderr output.
//! - All inputs are pre-loaded by the caller.
//! - Returns a [`ScanResult`] with structural flags and findings.

use std::collections::HashMap;

use crate::consts::{MCP_CONFIG_FILENAMES, MCP_PACKAGE_PREFIX, MCP_SERVERS_KEY};
use crate::result::ScanResult;

/// Scan a single asset and return findings.
///
/// **TODO: implement actual scanning logic.**
///
/// The stub below returns an empty `ScanResult` with `has_mcp_config`
/// computed from the same markers the main vettd app uses to detect MCP
/// server configs (see `consts::MCP_CONFIG_FILENAMES`, `consts::MCP_SERVERS_KEY`,
/// `consts::MCP_PACKAGE_PREFIX`). Replace the body with your real scan
/// implementation and delete this comment block.
///
/// # Arguments
///
/// - `text_files` — map of normalized relative paths to decoded UTF-8 content.
///   Binary files must be excluded by the caller.
/// - `all_paths` — complete list of normalized relative paths in the asset,
///   including binary files.
pub fn scan_asset(text_files: &HashMap<String, String>, all_paths: &[String]) -> ScanResult {
    let has_mcp_config = text_files.iter().any(|(path, content)| {
        MCP_CONFIG_FILENAMES.contains(&path.as_str())
            || content.contains(MCP_SERVERS_KEY)
            || ((path == "package.json" || path.ends_with("/package.json"))
                && content.contains(MCP_PACKAGE_PREFIX))
    });

    // TODO: run your checks here and populate `findings`.
    //
    // No `VTD-####` rule-ID block is allocated for this scanner yet — it's a
    // shared numbering scheme across vettd scanners. Claim a block from that
    // shared registry before assigning real `Finding::rule_id` values.
    ScanResult {
        findings: Vec::new(),
        has_mcp_config,
        file_count: all_paths.len(),
    }
}
