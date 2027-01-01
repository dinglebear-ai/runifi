use serde_json::{Map, Value, json};

use unifi::{
    api::ApiSourceFamily,
    capabilities::{Capability, all_capabilities},
};

pub fn tool_definitions() -> Vec<Value> {
    let capabilities = all_capabilities();
    let mut tools = capabilities
        .iter()
        .map(atomic_tool_definition)
        .collect::<Vec<_>>();
    tools.sort_by(|left, right| {
        left["name"]
            .as_str()
            .unwrap_or_default()
            .cmp(right["name"].as_str().unwrap_or_default())
    });

    tools
}

fn atomic_tool_definition(capability: &Capability) -> Value {
    json!({
        "name": capability.action,
        "description": atomic_description(capability),
        "annotations": {
            "auth_scope": capability.auth_scope.as_str(),
            "verification_mode": capability.verification_mode,
            "mutating": capability.mutating,
            "source": source_name(capability.source),
            "method": capability.method,
            "path": capability.path,
        },
        "inputSchema": atomic_input_schema(capability),
    })
}

fn atomic_description(capability: &Capability) -> String {
    let access =
        if !capability.mutating && capability.auth_scope == unifi::capabilities::AuthScope::Admin {
            "Read-only operation; requires UniFi admin authorization."
        } else if capability.mutating {
            "Mutating operation; requires UniFi admin authorization."
        } else {
            "Read-only operation."
        };
    match (capability.method.as_deref(), capability.path.as_deref()) {
        (Some(method), Some(path)) => format!(
            "{} Atomic UniFi {} operation: {method} {path}. {access}",
            capability.title,
            source_name(capability.source),
        ),
        _ => format!(
            "{} Atomic UniFi {} operation. {access}",
            capability.title,
            source_name(capability.source),
        ),
    }
}

fn atomic_input_schema(capability: &Capability) -> Value {
    match capability.action.as_str() {
        "unifi_get_client_stats" => client_stats_schema(),
        "unifi_get_client_wifi_details" => client_wifi_details_schema(),
        "get_client_rf_history" => client_rf_history_schema(),
        "events" => json!({
            "type": "object",
            "properties": {
                "limit": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "Maximum number of events to return."
                }
            },
            "additionalProperties": false
        }),
        "list_clients" | "list_devices" | "list_networks" | "list_wifi" | "get_system_info" => {
            hybrid_schema()
        }
        "clients" | "devices" | "wlans" | "health" | "alarms" | "sysinfo" | "me" => {
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            })
        }
        _ => generated_schema(capability),
    }
}

fn client_stats_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "client_id": {
                "type": "string",
                "description": "Client MAC address, UniFi client _id, or current client IP."
            },
            "granularity": {
                "type": "string",
                "enum": ["5minutes", "hourly", "daily", "monthly"],
                "description": "Historical report resolution. Defaults to hourly."
            },
            "duration": {
                "type": "string",
                "enum": ["hourly", "daily", "weekly", "monthly"],
                "description": "Lookback preset when start is omitted. Defaults to hourly."
            },
            "start": {
                "type": "integer",
                "minimum": 0,
                "description": "Optional range start as Unix epoch milliseconds."
            },
            "end": {
                "type": "integer",
                "minimum": 0,
                "description": "Optional range end as Unix epoch milliseconds. Defaults to now."
            }
        },
        "required": ["client_id"],
        "additionalProperties": false
    })
}

fn client_wifi_details_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "client_mac": {
                "type": "string",
                "description": "Client MAC address."
            }
        },
        "required": ["client_mac"],
        "additionalProperties": false
    })
}

fn client_rf_history_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "client_id": {
                "type": "string",
                "description": "Client MAC address, UniFi client _id, or current client IP."
            },
            "client_mac": {
                "type": "string",
                "description": "Client MAC address."
            },
            "ip": {
                "type": "string",
                "description": "Current client IPv4 address."
            },
            "granularity": {
                "type": "string",
                "enum": ["5minutes", "hourly", "daily", "monthly"],
                "description": "Historical report resolution. Auto-selected from the requested range when omitted."
            },
            "duration": {
                "type": "string",
                "enum": ["hourly", "daily", "weekly", "monthly"],
                "description": "Lookback preset when start is omitted. Defaults to daily."
            },
            "start": {
                "type": "integer",
                "minimum": 0,
                "description": "Optional range start as Unix epoch milliseconds."
            },
            "end": {
                "type": "integer",
                "minimum": 0,
                "description": "Optional range end as Unix epoch milliseconds. Defaults to now."
            },
            "ap_mac": {
                "type": "string",
                "description": "Optional AP MAC override used to correlate current AP/radio context."
            }
        },
        "anyOf": [
            {"required": ["client_id"]},
            {"required": ["client_mac"]},
            {"required": ["ip"]}
        ],
        "additionalProperties": false
    })
}

fn hybrid_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "prefer": {
                "type": "string",
                "enum": ["official", "internal"],
                "description": "Select the official or internal backend. Internal is the default."
            },
            "siteId": {
                "type": "string",
                "description": "Official UniFi site UUID. Supplying it without prefer selects the official backend."
            },
            "query": {
                "type": "object",
                "description": "Optional upstream query parameters."
            }
        },
        "additionalProperties": false
    })
}

fn generated_schema(capability: &Capability) -> Value {
    if capability.source == ApiSourceFamily::Official {
        static INPUTS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        let inputs = INPUTS.get_or_init(|| {
            serde_json::from_str(include_str!("../../data/network_inputs.json"))
                .expect("valid Network input schemas")
        });
        let key = format!(
            "{} {}",
            capability.method.as_deref().unwrap_or_default(),
            capability.path.as_deref().unwrap_or_default()
        );
        if let Some(schema) = inputs.get(&key) {
            return schema.clone();
        }
    }
    let mut properties = Map::new();
    let mut required = Vec::new();

    if let Some(path) = capability.path.as_deref() {
        for parameter in path_parameters(path) {
            properties.insert(parameter.clone(), path_parameter_schema(&parameter));
            required.push(Value::String(parameter));
        }
    }

    if let Some(cmd) = unifi::capabilities::internal_network::command(&capability.action) {
        for field in unifi::capabilities::internal_network::command_fields(cmd) {
            let shape = match *field {
                "macs" => {
                    json!({"type":"array","items":{"type":"string","minLength":1},"minItems":1})
                }
                "port_idx" | "expire" | "minutes" => json!({"type":"integer","minimum":1}),
                _ => json!({"type":"string","minLength":1}),
            };
            properties.insert(field.to_string(), shape);
            required.push(json!(field));
        }
        properties.insert("body".into(), json!({"type":"object","description":"Optional controller-specific arguments. The command is fixed by this tool."}));
    } else {
        let path = capability.path.as_deref().unwrap_or_default();
        let query = match path {
            "/v2/clients/active" => {
                json!({"include_traffic_usage":{"type":"boolean"},"include_unifi_devices":{"type":"boolean"}})
            }
            "/v2/clients/history" => {
                json!({"within_hours":{"type":"integer","minimum":0},"only_non_blocked":{"type":"boolean"},"include_unifi_devices":{"type":"boolean"}})
            }
            "/v2/traffic" => {
                json!({"start":{"type":"integer"},"end":{"type":"integer"},"includeTrafficUsage":{"type":"boolean"},"includeUnidentified":{"type":"boolean"}})
            }
            "/v2/aggregated-dashboard" => json!({"historySeconds":{"type":"integer","minimum":0}}),
            "/v2/settings/ips/available-categories" => {
                json!({"memoryOptimized":{"type":"boolean"}})
            }
            _ => json!({}),
        };
        properties.insert("query".into(), json!({"type":"object","properties":query,"description":"Optional controller query parameters."}));
        if capability.method.as_deref() != Some("GET") {
            let mut body = internal_body(capability);
            if capability.mutating
                && matches!(capability.method.as_deref(), Some("POST" | "PUT" | "PATCH"))
            {
                required.push(json!("body"));
                body["minProperties"] = json!(1);
            }
            properties.insert("body".into(), body);
        }
    }

    let mut schema = Map::new();
    schema.insert("type".to_string(), Value::String("object".to_string()));
    schema.insert("properties".to_string(), Value::Object(properties));
    if !required.is_empty() {
        schema.insert("required".to_string(), Value::Array(required));
    }
    schema.insert("additionalProperties".to_string(), Value::Bool(false));
    Value::Object(schema)
}

fn internal_body(capability: &Capability) -> Value {
    let path = capability.path.as_deref().unwrap_or_default();
    let fields = match path {
        "/stat/alluser" | "/stat/guest" => json!({"within":{"type":"integer","minimum":0}}),
        p if p.starts_with("/stat/report/")
            || p == "/stat/session"
            || p == "/stat/authorization" =>
        {
            json!({"start":{"type":"integer"},"end":{"type":"integer"},"attrs":{"type":"array","items":{"type":"string"}},"mac":{"type":"string"}})
        }
        "/rest/user/{client_id}" | "/upd/user/{client_id}" => {
            json!({"name":{"type":"string"},"note":{"type":"string"},"fixed_ip":{"type":"string"},"use_fixedip":{"type":"boolean"},"usergroup_id":{"type":"string"},"fixed_ap_enabled":{"type":"boolean"},"fixed_ap_mac":{"type":"string"}})
        }
        "/rest/device/{device_id}" | "/upd/device/{device_id}" => {
            json!({"name":{"type":"string"},"disabled":{"type":"boolean"},"outlet_overrides":{"type":"array","items":{"type":"object"}},"port_overrides":{"type":"array","items":{"type":"object"}},"radio_table":{"type":"array","items":{"type":"object"}}})
        }
        "/v2/firewall-policies/batch-reorder" => {
            json!({"source_zone_id":{"type":"string"},"destination_zone_id":{"type":"string"},"before_predefined_ids":{"type":"array","items":{"type":"string"}},"after_predefined_ids":{"type":"array","items":{"type":"string"}}})
        }
        "/rest/networkconf" | "/rest/networkconf/{config_id}" => {
            json!({"name":{"type":"string"},"purpose":{"type":"string"},"enabled":{"type":"boolean"},"vlan":{"type":"integer"},"ip_subnet":{"type":"string"}})
        }
        "/rest/tag" | "/rest/tag/{tag_id}" => {
            json!({"name":{"type":"string"},"member_table":{"type":"array","items":{"type":"string"}}})
        }
        "/rest/dynamicdns" | "/rest/dynamicdns/{entry_id}" => {
            json!({"service":{"type":"string"},"host_name":{"type":"string"},"interface":{"type":"string"},"enabled":{"type":"boolean"}})
        }
        "/rest/firewallgroup" | "/rest/firewallgroup/{group_id}" => {
            json!({"name":{"type":"string"},"group_type":{"type":"string"},"group_members":{"type":"array","items":{"type":"string"}}})
        }
        "/rest/portforward" | "/rest/portforward/{rule_id}" => {
            json!({"name":{"type":"string"},"enabled":{"type":"boolean"},"proto":{"type":"string"},"dst_port":{"type":"string"},"fwd":{"type":"string"},"fwd_port":{"type":"string"}})
        }
        "/rest/wlanconf" | "/rest/wlanconf/{wlan_id}" => {
            json!({"name":{"type":"string"},"enabled":{"type":"boolean"},"is_guest":{"type":"boolean"},"networkconf_id":{"type":"string"},"hide_ssid":{"type":"boolean"},"wlan_bands":{"type":"array","items":{"type":"string"}}})
        }
        "/rest/usergroup" | "/rest/usergroup/{group_id}" => {
            json!({"name":{"type":"string"},"qos_rate_max_down":{"type":"integer"},"qos_rate_max_up":{"type":"integer"}})
        }
        "/v2/apgroups" | "/v2/apgroups/{group_id}" => {
            json!({"name":{"type":"string"},"device_macs":{"type":"array","items":{"type":"string"}}})
        }
        "/v2/static-dns" | "/v2/static-dns/{record_id}" => {
            json!({"key":{"type":"string"},"value":{"type":"string"},"record_type":{"type":"string"},"ttl":{"type":"integer","minimum":0},"enabled":{"type":"boolean"}})
        }
        "/v2/system-log/all" | "/v2/system-log/count" | "/v2/system-log/critical" => {
            json!({"timestampFrom":{"type":"integer"},"timestampTo":{"type":"integer"},"pageNumber":{"type":"integer"},"pageSize":{"type":"integer"}})
        }
        "/v2/firewall-policies" | "/v2/firewall-policies/{policy_id}" => {
            json!({"name":{"type":"string"},"enabled":{"type":"boolean"},"source":{"type":"object"},"destination":{"type":"object"},"action":{"type":"string"}})
        }
        p if p.starts_with("/stat/")
            || p.starts_with("/set/setting/")
            || p.starts_with("/rest/setting/")
            || p.starts_with("/v1/connector/") =>
        {
            json!({})
        }
        _ => json!({"name":{"type":"string"},"enabled":{"type":"boolean"}}),
    };
    json!({"type":"object","properties":fields,"description":format!("{}: controller JSON fields; for updates supply the complete configuration required by this firmware.",capability.title)})
}

fn path_parameters(path: &str) -> Vec<String> {
    let mut parameters = Vec::new();
    let mut remaining = path;
    while let Some(start) = remaining.find('{') {
        let after = &remaining[start + 1..];
        let Some(end) = after.find('}') else {
            break;
        };
        let parameter = &after[..end];
        if !parameter.is_empty() {
            parameters.push(parameter.to_string());
        }
        remaining = &after[end + 1..];
    }
    if path.contains("*path") {
        parameters.push("path".to_string());
    }
    parameters.sort();
    parameters.dedup();
    parameters
}

fn path_parameter_schema(name: &str) -> Value {
    json!({
        "description": format!("Required path parameter: {name}."),
        "type": "string", "minLength": 1
    })
}

fn source_name(source: ApiSourceFamily) -> &'static str {
    match source {
        ApiSourceFamily::Official => "official",
        ApiSourceFamily::Internal => "internal",
        ApiSourceFamily::Hybrid => "hybrid",
    }
}
