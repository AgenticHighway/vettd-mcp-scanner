//! Output type for a single scan.

use crate::finding::Finding;

/// The result of scanning one asset (e.g. an MCP server config, a repo).
#[derive(Debug, Clone)]
pub struct ScanResult {
    /// All findings produced by the scanner.
    pub findings: Vec<Finding>,

    /// Whether an MCP server config was detected (see `consts::MCP_CONFIG_FILENAMES`,
    /// `consts::MCP_SERVERS_KEY`, `consts::MCP_PACKAGE_PREFIX`).
    pub has_mcp_config: bool,

    /// Total number of paths in the asset (text + binary).
    pub file_count: usize,
}
