//! Shared constants for the MCP scanner.
//!
//! Any constant used in more than one module, or that may need to be shared
//! with callers, lives here instead of in the file that first needs it.

/// Scanner version. Bump when the scanner's output shape or rule set changes,
/// so callers can detect stale scan results and trigger re-scans.
pub const CURRENT_SCANNER_VERSION: u32 = 1;

/// Default `source` value for findings produced by this scanner.
pub const DEFAULT_SOURCE: &str = "vettd";

/// Required prefix for the `detail` field on file-specific findings.
///
/// The full format is:
///
/// ```text
/// Detected in <filepath>:<linenum> — `snippet`
/// ```
///
/// Emit `detail` strings in this format for any finding that has an
/// associated file and line number, so downstream chain detection can
/// co-locate related findings by parsing the filepath back out.
pub const DETAIL_DETECTED_IN_PREFIX: &str = "Detected in ";

// ── MCP server config markers ─────────────────────────────────────────────
// Known filenames and content markers that indicate an MCP server config,
// per the main vettd app's `artifact-analyzer.ts` `detectMcpServers`.

/// Filenames that, if present at any path, indicate an MCP server config.
pub const MCP_CONFIG_FILENAMES: &[&str] = &[
    "mcp.json",
    "claude_desktop_config.json",
    ".cursor/mcp.json",
    ".vscode/mcp.json",
];

/// JSON key that indicates an MCP server config when found in file content.
pub const MCP_SERVERS_KEY: &str = "\"mcpServers\"";

/// npm package prefix that indicates an MCP server dependency in package.json.
pub const MCP_PACKAGE_PREFIX: &str = "@modelcontextprotocol";
