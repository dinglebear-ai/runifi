use serde_json::Value;
use unifi_rmcp::mcp::schemas::tool_definitions;

fn tool<'a>(tools: &'a [Value], name: &str) -> &'a Value {
    tools
        .iter()
        .find(|tool| tool["name"] == name)
        .unwrap_or_else(|| panic!("missing tool {name}"))
}

#[test]
fn schema_exposes_only_atomic_tools() {
    let tools = tool_definitions();

    for name in [
        "clients",
        "official_list_clients",
        "unifi_list_alarms",
        "unifi_create_firewall_policy",
        "unifi_get_client_stats",
        "unifi_get_client_wifi_details",
        "get_client_rf_history",
    ] {
        tool(&tools, name);
    }

    assert!(tools.iter().all(|t| t["name"] != "unifi"));
    assert_eq!(tools.len(), unifi::capabilities::all_capabilities().len());
}

#[test]
fn client_stats_atomic_schema_is_explicit() {
    let tools = tool_definitions();
    let schema = &tool(&tools, "unifi_get_client_stats")["inputSchema"];
    let properties = schema["properties"].as_object().expect("properties");
    let required = schema["required"].as_array().expect("required");

    assert!(properties.contains_key("client_id"));
    assert!(properties.contains_key("granularity"));
    assert!(properties.contains_key("duration"));
    assert!(properties.contains_key("start"));
    assert!(properties.contains_key("end"));
    assert!(required.iter().any(|value| value == "client_id"));

    let granularities = properties["granularity"]["enum"]
        .as_array()
        .expect("granularity enum");
    for value in ["5minutes", "hourly", "daily", "monthly"] {
        assert!(
            granularities.iter().any(|entry| entry == value),
            "missing granularity {value}"
        );
    }
    assert_eq!(schema["additionalProperties"], false);
}

#[test]
fn rf_history_atomic_schema_accepts_mac_ip_or_identifier() {
    let tools = tool_definitions();
    let schema = &tool(&tools, "get_client_rf_history")["inputSchema"];
    let properties = schema["properties"].as_object().expect("properties");

    for field in [
        "client_id",
        "client_mac",
        "ip",
        "granularity",
        "duration",
        "start",
        "end",
        "ap_mac",
    ] {
        assert!(properties.contains_key(field), "missing {field}");
    }

    assert!(
        schema["anyOf"]
            .as_array()
            .expect("selector anyOf")
            .iter()
            .any(|entry| entry["required"] == serde_json::json!(["client_mac"]))
    );
}

#[test]
fn official_atomic_schema_exposes_path_parameters_directly() {
    let tools = tool_definitions();
    let schema = &tool(&tools, "official_get_network_details")["inputSchema"];
    let properties = schema["properties"].as_object().expect("properties");
    let required = schema["required"].as_array().expect("required");

    assert!(properties.contains_key("siteId"));
    assert!(properties.contains_key("networkId"));
    assert!(properties.contains_key("query"));
    assert!(
        !required.iter().any(|value| value == "siteId")
            && required.iter().any(|value| value == "networkId")
    );
}

#[test]
fn every_atomic_tool_has_a_unique_name_and_matching_permissions() {
    use unifi::capabilities::{AuthScope, find_capability};
    let tools = tool_definitions();
    let mut seen = std::collections::HashSet::new();
    for def in &tools {
        let name = def["name"].as_str().unwrap();
        assert!(seen.insert(name), "{name}");
        assert!(name.len() <= 64, "{name}");
        let cap = find_capability(name).unwrap();
        assert_eq!(def["annotations"]["auth_scope"], cap.auth_scope.as_str());
        if cap.mutating {
            assert_eq!(cap.auth_scope, AuthScope::Admin);
            assert_ne!(cap.method.as_deref(), Some("GET"), "{name}");
        }
        let schema = &def["inputSchema"];
        assert_eq!(schema["type"], "object");
        for key in schema["required"].as_array().into_iter().flatten() {
            assert!(
                schema["properties"].get(key.as_str().unwrap()).is_some(),
                "{name}: {key}"
            );
        }
    }
    assert_eq!(seen.len(), 369);
    assert_eq!(
        tool(&tools, "official_list_clients")["inputSchema"]["properties"]["query"]["properties"]["limit"]
            ["maximum"],
        200
    );
    assert_eq!(
        tool(&tools, "unifi_block_client")["inputSchema"]["allOf"][0]["oneOf"][0]["required"],
        serde_json::json!(["mac"])
    );
    assert_eq!(
        tool(&tools, "unifi_power_cycle_port")["inputSchema"]["properties"]["port_idx"]["type"],
        "integer"
    );
}

#[test]
fn initialize_identity_matches_registry_and_atomic_tool_contract() {
    use rmcp::ServerHandler;

    let server = unifi_rmcp::mcp::rmcp_server(unifi_rmcp::testing::loopback_state());
    let info = server.get_info();
    let registry: Value = serde_json::from_str(include_str!("../server.json")).unwrap();
    let identity = serde_json::to_value(info.server_info).unwrap();
    for key in ["title", "description", "websiteUrl", "version"] {
        assert_eq!(identity[key], registry[key], "{key}");
    }
    let instructions = info.instructions.unwrap();
    for text in [
        "tools/list",
        "unifi://schema/mcp-tool",
        "compatibility-only",
        "unifi:read",
        "unifi:admin",
        "server-side",
    ] {
        assert!(instructions.contains(text), "missing {text}");
    }
}

#[test]
fn input_schema_distinguishes_verified_fields_from_firmware_extensions() {
    let tools = tool_definitions();
    let dns = &tool(&tools, "unifi_create_dns_record")["inputSchema"]["properties"]["body"];
    assert_eq!(dns["properties"]["ttl"]["type"], "integer");
    assert_eq!(dns["properties"]["port"]["type"], "integer");
    assert_eq!(dns["additionalProperties"], true);

    let forwarding_alias = &tool(&tools, "official_get_firewall_policy_ordering")["inputSchema"]["properties"]
        ["query"];
    assert_eq!(
        forwarding_alias["properties"]["firewallZoneId"]["format"],
        "uuid"
    );
    assert!(forwarding_alias["anyOf"].is_array());

    let event = tool(&tools, "unifi_get_ips_events");
    assert_eq!(event["annotations"]["path"], "/v2/system-log/all");
    assert_eq!(
        event["inputSchema"]["properties"]["body"]["properties"]["keys"]["type"],
        "array"
    );

    let unknown = &tool(&tools, "unifi_update_site_ntp")["inputSchema"]["properties"]["body"];
    assert_eq!(unknown["properties"], serde_json::json!({}));
    assert!(
        unknown["description"]
            .as_str()
            .unwrap()
            .contains("no verified operation-specific")
    );
    assert_eq!(unknown["additionalProperties"], true);
}

#[test]
fn published_schema_gap_inventory_matches_discovery() {
    let tools = tool_definitions();
    let snapshot: Value =
        serde_json::from_str(include_str!("../data/mcp_schema_gaps.json")).unwrap();
    for field in ["query", "body"] {
        let present: Vec<_> = tools
            .iter()
            .filter(|tool| tool["inputSchema"]["properties"].get(field).is_some())
            .collect();
        let empty: std::collections::BTreeSet<_> = present
            .iter()
            .filter(|tool| {
                tool["inputSchema"]["properties"][field]["properties"]
                    .as_object()
                    .is_none_or(|properties| properties.is_empty())
            })
            .map(|tool| tool["name"].as_str().unwrap())
            .collect();
        let listed: std::collections::BTreeSet<_> = snapshot[field]["by_source"]
            .as_object()
            .unwrap()
            .values()
            .flat_map(|group| group.as_array().unwrap())
            .map(|name| name.as_str().unwrap())
            .collect();
        assert_eq!(
            present.len(),
            snapshot[field]["present"].as_u64().unwrap() as usize
        );
        assert_eq!(empty, listed, "{field} field inventory changed");
    }
}
