use std::{fs, process::Command};

fn unifi_bin() -> &'static str {
    env!("CARGO_BIN_EXE_runifi")
}

fn make_fake_binary(dir: &std::path::Path) {
    let path = dir.join("unifi");
    fs::write(&path, "#!/usr/bin/env sh\nexit 0\n").unwrap();
    let mut perms = fs::metadata(&path).unwrap().permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        perms.set_mode(0o755);
    }
    fs::set_permissions(path, perms).unwrap();
}

#[test]
fn version_banner_uses_runifi_identity() {
    let output = Command::new(unifi_bin()).arg("--version").output().unwrap();

    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stdout).starts_with("runifi "),
        "version banner should use the installed binary name"
    );
}

#[test]
fn cargo_package_uses_unifi_rmcp_identity() {
    assert_eq!(env!("CARGO_PKG_NAME"), "unifi-rmcp");
}

#[test]
fn setup_plugin_hook_no_repair_json_contract() {
    let home = tempfile::tempdir().unwrap();
    let bin_dir = tempfile::tempdir().unwrap();
    make_fake_binary(bin_dir.path());

    let output = Command::new(unifi_bin())
        .args(["--json", "setup", "plugin-hook", "--no-repair"])
        .env("UNIFI_MCP_HOME", home.path().join(".unifi-test"))
        .env("HOME", bin_dir.path())
        .env("PATH", bin_dir.path())
        .output()
        .unwrap();

    assert!(
        !output.status.success(),
        "no-repair should report missing appdata/env as blocking"
    );
    assert!(!bin_dir.path().join(".local/bin/runifi").exists());
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["exit_policy"], "blocking_failure");
    assert_eq!(payload["ran_repair"], false);
    assert_eq!(payload["no_repair"], true);
    assert!(
        payload["blocking_failures"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "appdata_dir")
    );
    assert!(
        payload["advisory_failures"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "env_file")
    );
    assert!(!home.path().join(".unifi-test").exists());
}

/// The hook now calls the binary directly (no plugin-setup.sh wrapper). This
/// verifies `apply_plugin_options()` maps `CLAUDE_PLUGIN_OPTION_*` into the
/// `UNIFI_*` env vars the setup checks read: `CLAUDE_PLUGIN_DATA` reaches
/// `appdata_dir` and `CLAUDE_PLUGIN_OPTION_MCP_PORT` reaches `port_check`.
#[test]
fn plugin_hook_maps_plugin_options_into_env() {
    let data = tempfile::tempdir().unwrap();
    let bin_dir = tempfile::tempdir().unwrap();
    make_fake_binary(bin_dir.path());
    let appdata = data.path().join("appdata");
    fs::create_dir_all(&appdata).unwrap();

    // A free high port to prove the option flows into port_check.
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let output = Command::new(unifi_bin())
        .args(["--json", "setup", "plugin-hook", "--no-repair"])
        .env_remove("UNIFI_MCP_PORT")
        .env("HOME", bin_dir.path())
        .env("PATH", bin_dir.path())
        .env("UNIFI_MCP_HOME", &appdata)
        .env("CLAUDE_PLUGIN_OPTION_MCP_PORT", port.to_string())
        .output()
        .unwrap();

    assert!(!bin_dir.path().join(".local/bin/runifi").exists());
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();

    // appdata_dir resolves to CLAUDE_PLUGIN_DATA (mapped to UNIFI_MCP_HOME).
    let appdata_detail = payload["check"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "appdata_dir")
        .map(|c| c["detail"].as_str().unwrap_or_default().to_string())
        .unwrap_or_default();
    assert_eq!(appdata_detail, appdata.display().to_string());

    // port_check targets the mapped CLAUDE_PLUGIN_OPTION_MCP_PORT value.
    let port_detail = payload["check"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "mcp_port")
        .map(|c| c["detail"].as_str().unwrap_or_default().to_string())
        .unwrap_or_default();
    assert!(
        port_detail.contains(&port.to_string()),
        "port_check detail should mention mapped port {port}, got: {port_detail}"
    );
}

/// Claude Code plugin hooks were retired. `setup plugin-hook` survives as a
/// manual command, but the plugin must not ship a hooks config that runs it
/// automatically.
#[test]
fn plugin_ships_no_claude_hooks() {
    let plugin_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugins/unifi");
    assert!(
        !plugin_root.join("hooks").exists(),
        "plugins/unifi/hooks must not be reintroduced"
    );
    for manifest in [".claude-plugin/plugin.json", ".codex-plugin/plugin.json"] {
        let value: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(plugin_root.join(manifest)).unwrap()).unwrap();
        assert!(
            value.get("hooks").is_none(),
            "{manifest} must not declare hooks"
        );
    }
}

#[test]
fn doctor_reads_the_env_file() {
    let home = tempfile::tempdir().unwrap();
    let data = home.path().join(".unifi-rmcp");
    fs::create_dir(&data).unwrap();
    fs::write(data.join(".env"), "UNIFI_API_KEY=from-env-file\n").unwrap();

    let output = Command::new(unifi_bin())
        .args(["doctor", "--json"])
        .current_dir(home.path())
        .env_clear()
        .env("HOME", home.path())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    let checks: serde_json::Value = serde_json::from_str(&text).unwrap();
    // A container reads /data/.env instead.
    if std::path::Path::new("/.dockerenv").exists() {
        return;
    }
    let key = checks
        .as_array()
        .or_else(|| checks["checks"].as_array())
        .unwrap()
        .iter()
        .find(|check| check["name"] == "UNIFI_API_KEY")
        .unwrap();
    assert_eq!(key["ok"], true, "{text}");
    assert!(!text.contains("from-env-file"));
}
