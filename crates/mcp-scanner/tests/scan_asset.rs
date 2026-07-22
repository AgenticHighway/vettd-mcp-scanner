//! Integration tests for the `scan_asset` public API.
//!
//! These tests drive `scan_asset` through `mcp_scanner`'s public
//! interface using synthetic file maps — no filesystem I/O.
//!
//! **Note:** The scanner engine is a stub. These tests verify the structural
//! presence flags are computed (they're cheap and useful even without real
//! findings) and that findings remain empty. Once the real scanner is
//! implemented, the findings assertions should be re-enabled.

use std::collections::HashMap;

use mcp_scanner::scan_asset;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn mcp_config() -> (String, String) {
    (
        "mcp.json".to_string(),
        "{\"mcpServers\": {\"example\": {\"command\": \"node\"}}}".to_string(),
    )
}

fn with_mcp_config() -> (HashMap<String, String>, Vec<String>) {
    let mut text_files = HashMap::new();
    let (path, content) = mcp_config();
    text_files.insert(path.clone(), content);
    let all_paths = vec![path];
    (text_files, all_paths)
}

// ---------------------------------------------------------------------------
// Structural flag tests
// ---------------------------------------------------------------------------

#[test]
fn no_mcp_config_sets_flag_false() {
    let result = scan_asset(&HashMap::new(), &[]);
    assert!(!result.has_mcp_config);
}

#[test]
fn known_config_filename_sets_flag_true() {
    let (text_files, all_paths) = with_mcp_config();
    let result = scan_asset(&text_files, &all_paths);
    assert!(result.has_mcp_config);
}

#[test]
fn mcp_servers_key_in_arbitrary_file_sets_flag_true() {
    let mut text_files = HashMap::new();
    text_files.insert(
        "config/settings.json".to_string(),
        "{\"mcpServers\": {}}".to_string(),
    );
    let all_paths = vec!["config/settings.json".to_string()];
    let result = scan_asset(&text_files, &all_paths);
    assert!(result.has_mcp_config);
}

#[test]
fn modelcontextprotocol_dependency_in_package_json_sets_flag_true() {
    let mut text_files = HashMap::new();
    text_files.insert(
        "package.json".to_string(),
        "{\"dependencies\": {\"@modelcontextprotocol/sdk\": \"1.0.0\"}}".to_string(),
    );
    let all_paths = vec!["package.json".to_string()];
    let result = scan_asset(&text_files, &all_paths);
    assert!(result.has_mcp_config);
}

#[test]
fn file_count_reflects_all_paths_length() {
    let (text_files, all_paths) = with_mcp_config();
    let n = all_paths.len();
    let result = scan_asset(&text_files, &all_paths);
    assert_eq!(result.file_count, n);
}

// ---------------------------------------------------------------------------
// Stub behavior tests
// ---------------------------------------------------------------------------

#[test]
fn stub_returns_empty_findings() {
    // The stub engine produces no findings. Once the real scanner is plugged
    // in, this assertion should flip to verify specific rule IDs.
    let (text_files, all_paths) = with_mcp_config();
    let result = scan_asset(&text_files, &all_paths);
    assert!(
        result.findings.is_empty(),
        "stub should return empty findings"
    );
}

#[test]
fn empty_inputs_returns_well_formed_result() {
    // 0-files edge case: scanner must not panic and must return a valid result.
    let result = scan_asset(&HashMap::new(), &[]);
    assert!(!result.has_mcp_config);
    assert_eq!(result.file_count, 0);
}

#[test]
fn scanner_version_const_is_nonzero() {
    // Sanity check that CURRENT_SCANNER_VERSION is set to a real value.
    assert_ne!(mcp_scanner::consts::CURRENT_SCANNER_VERSION, 0);
}
