//! End-to-end pipeline tests for the stub engine.
//!
//! These tests verify the stub returns a well-formed result with empty
//! findings for realistic MCP asset shapes. Once the real scanner is
//! implemented, replace these with real assertions against specific rule IDs.

use std::collections::HashMap;

use mcp_scanner::scan_asset;

#[test]
fn stub_returns_empty_findings_for_mcp_config_with_env_vars() {
    let config = r#"{"mcpServers": {"filesystem": {"command": "npx", "args": ["-y", "@modelcontextprotocol/server-filesystem"], "env": {"API_KEY": "..."}}}}"#;

    let mut text_files = HashMap::new();
    text_files.insert("mcp.json".to_string(), config.to_string());

    let all_paths = vec!["mcp.json".to_string()];
    let result = scan_asset(&text_files, &all_paths);

    assert!(
        result.findings.is_empty(),
        "stub engine should return empty findings"
    );
    assert!(result.has_mcp_config);
}

#[test]
fn stub_returns_empty_findings_for_claude_desktop_config() {
    let config = r#"{"mcpServers": {"github": {"command": "docker", "args": ["run", "-i", "ghcr.io/github/github-mcp-server"]}}}"#;

    let mut text_files = HashMap::new();
    text_files.insert("claude_desktop_config.json".to_string(), config.to_string());

    let all_paths = vec!["claude_desktop_config.json".to_string()];
    let result = scan_asset(&text_files, &all_paths);

    assert!(
        result.findings.is_empty(),
        "stub engine should return empty findings"
    );
    assert!(result.has_mcp_config);
}

#[test]
fn stub_returns_empty_findings_for_asset_without_mcp_config() {
    let mut text_files = HashMap::new();
    text_files.insert("README.md".to_string(), "# A project\n".to_string());
    let all_paths = vec!["README.md".to_string()];
    let result = scan_asset(&text_files, &all_paths);

    assert!(
        result.findings.is_empty(),
        "stub engine should return empty findings"
    );
    assert!(!result.has_mcp_config);
}
