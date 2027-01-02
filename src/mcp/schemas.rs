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
    // Keep schema metadata aligned with the existing internal request normalization.
    let mut effective = capability.clone();
    if let Some((method, path)) = match capability.action.as_str() {
        "events" | "unifi_recent_events" | "unifi_get_ips_events" => {
            Some(("POST", "/v2/system-log/all"))
        }
        "unifi_get_traffic_flow_statistics" => Some(("POST", "/v2/traffic-flows")),
        "unifi_get_gateway_settings" => Some(("GET", "/get/setting/mgmt")),
        _ => None,
    } {
        effective.method = Some(method.to_string());
        effective.path = Some(path.to_string());
    }
    let capability = &effective;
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
        "outputSchema": atomic_output_schema(capability),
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
            hybrid_schema(capability.action.as_str())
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

fn hybrid_schema(action: &str) -> Value {
    let mut schema = json!({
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
                "description": "Known scalar query parameters for the selected official or internal backend.",
                "additionalProperties": {"type": ["string", "number", "boolean", "null"]}
            }
        },
        "additionalProperties": false
    });
    let official_path = match action {
        "list_clients" => "/v1/sites/{siteId}/clients",
        "list_devices" => "/v1/sites/{siteId}/devices",
        "list_networks" => "/v1/sites/{siteId}/networks",
        "list_wifi" => "/v1/sites/{siteId}/wifi/broadcasts",
        "get_system_info" => "/v1/info",
        _ => return schema,
    };
    static INPUTS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let inputs = INPUTS.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/network_inputs.json"))
            .expect("valid Network input schemas")
    });
    if let Some(query_fields) = inputs
        .get(format!("GET {official_path}"))
        .and_then(|input| input.pointer("/properties/query/properties"))
    {
        schema["properties"]["query"]["properties"] = query_fields.clone();
        schema["properties"]["query"]["description"] = json!(
            "Documented official query fields when the official backend is selected; the internal backend accepts its own scalar parameters."
        );
    }
    schema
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
    let mut command_requirements = Vec::new();

    if let Some(path) = capability.path.as_deref() {
        for parameter in path_parameters(path) {
            properties.insert(parameter.clone(), path_parameter_schema(&parameter));
            required.push(Value::String(parameter));
        }
    }

    if let Some(cmd) = unifi::capabilities::internal_network::command(&capability.action) {
        let mut body_properties = Map::new();
        for field in unifi::capabilities::internal_network::command_fields(cmd) {
            let shape = match *field {
                "macs" => {
                    json!({"type":"array","items":{"type":"string","minLength":1},"minItems":1})
                }
                "port_idx" | "expire" | "minutes" => json!({"type":"integer","minimum":1}),
                _ => json!({"type":"string","minLength":1}),
            };
            properties.insert(field.to_string(), shape.clone());
            body_properties.insert(field.to_string(), shape);
            command_requirements.push(json!({"oneOf": [
                {"required": [field]},
                {"required": ["body"], "properties": {"body": {"required": [field]}}}
            ]}));
        }
        body_properties.insert(
            "cmd".into(),
            json!({"type":"string","const":cmd,"description":"Fixed command; omit it."}),
        );
        properties.insert("body".into(), json!({
            "type":"object",
            "properties":body_properties,
            "additionalProperties":true,
            "description":"Optional compatibility arguments; pass each known command field either at the top level or here, never both. The command is fixed by this tool."
        }));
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
        properties.insert("query".into(), json!({
            "type":"object",
            "properties":query,
            "additionalProperties":{"type":["string","number","boolean","null"]},
            "description":"Documented fields where known; scalar controller firmware extensions are accepted. Omit query if no fields are needed."
        }));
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
    if !command_requirements.is_empty() {
        schema.insert("allOf".to_string(), Value::Array(command_requirements));
    }
    schema.insert("additionalProperties".to_string(), Value::Bool(false));
    Value::Object(schema)
}

fn internal_body(capability: &Capability) -> Value {
    let path = capability.path.as_deref().unwrap_or_default();
    let fields = match path {
        "/stat/alluser" | "/stat/guest" | "/stat/rogueap" => json!({
            "within":{"type":"integer","minimum":0}
        }),
        "/stat/stadpi" => json!({
            "type":{"type":"string","enum":["by_cat","by_app"]},
            "macs":{"type":"array","items":{"type":"string"}}
        }),
        "/stat/sitedpi" => json!({
            "type":{"type":"string","enum":["by_cat","by_app"]},
            "cats":{"type":"array","items":{"type":"integer"}}
        }),
        "/set/setting/mgmt" => json!({"led_enabled":{"type":"boolean"}}),
        "/v2/traffic-flows" => json!({
            "timestampFrom":{"type":"integer"},
            "timestampTo":{"type":"integer"},
            "pageNumber":{"type":"integer","minimum":0},
            "pageSize":{"type":"integer","minimum":1},
            "search_text":{"type":"string"},
            "skip_count":{"type":"boolean"}
        }),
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
            json!({
                "timestampFrom":{"type":"integer"},"timestampTo":{"type":"integer"},
                "pageNumber":{"type":"integer","minimum":0},"pageSize":{"type":"integer","minimum":1},
                "severities":{"type":"array","items":{"type":"string"}},
                "categories":{"type":"array","items":{"type":"string"}},
                "keys":{"type":"array","items":{"type":"string"}},
                "searchText":{"type":"string"},
                "type":{"type":"string"}
            })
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
        _ => json!({}),
    };
    static INPUT_FIELDS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let hints = INPUT_FIELDS.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/internal_input_fields.json"))
            .expect("valid internal controller field hints")
    });
    let mut fields = fields.as_object().cloned().unwrap_or_default();
    if let Some(known) = hints.get(path)
        && let Some(properties) = known["properties"].as_object()
    {
        fields.extend(properties.clone());
    }
    let evidence = hints.get(path).and_then(|hint| hint["source"].as_str());
    let description = if capability.source == ApiSourceFamily::Official
        && path.starts_with("/v1/connector/")
    {
        "Connector JSON body is specific to the selected bounded upstream integration operation; consult that operation's specification.".to_string()
    } else if let Some(evidence) = evidence {
        format!(
            "{}: observed controller fields from {evidence}; firmware-specific fields may differ. Supply the complete configuration required by the controller.",
            capability.title
        )
    } else if fields.is_empty() {
        format!(
            "{}: this private controller endpoint has no verified operation-specific body fields. Supply a controller-compatible object from existing configuration or primary documentation; do not guess fields.",
            capability.title
        )
    } else {
        format!(
            "{}: observed controller JSON fields; firmware-specific fields may differ. For updates supply the complete configuration required by this firmware.",
            capability.title
        )
    };
    json!({"type":"object","properties":fields,"additionalProperties":true,"description":description})
}

fn atomic_output_schema(capability: &Capability) -> Value {
    static OUTPUTS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let known = OUTPUTS.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/network_outputs.json"))
            .expect("valid Network output schemas")
    });
    let key = format!(
        "{} {}",
        capability.method.as_deref().unwrap_or_default(),
        capability.path.as_deref().unwrap_or_default()
    );
    let mut result_schema = json!({
        "type": ["object", "array", "string", "number", "boolean", "null"],
        "description": "Original controller response. Firmware-dependent payloads are retained without coercion."
    });
    if capability.source == ApiSourceFamily::Official
        && let Some(documented) = known.get(&key)
    {
        result_schema = json!({
            "description": "Documented success shape from the pinned Network OpenAPI, or an unmodified firmware-specific response.",
            "anyOf": [documented, result_schema]
        });
    }
    // These two composites construct their output locally, rather than
    // passing through a private firmware-dependent JSON result.
    match capability.action.as_str() {
        "get_client_rf_history" => {
            result_schema = json!({
                "type": "object",
                "properties": {
                    "client": {
                        "type": "object",
                        "properties": {
                            "mac":{"type":"string"},
                            "ip":{"type":["string","null"]},
                            "name":{"type":["string","null"]}
                        },
                        "required":["mac","ip","name"]
                    },
                    "range": {
                        "type":"object",
                        "properties":{
                            "start":{"type":"integer"},
                            "end":{"type":"integer"},
                            "granularity":{"type":"string","enum":["5minutes","hourly","daily","monthly"]}
                        },
                        "required":["start","end","granularity"]
                    },
                    "current":{"type":["object","null"]},
                    "ap_context":{"type":["object","null"]},
                    "timeline":{"type":"array","items":{"type":"object"}},
                    "warnings":{"type":"array","items":{"type":"string"}},
                    "session_semantics":{"type":"string"}
                },
                "required":["client","range","current","ap_context","timeline","warnings","session_semantics"]
            });
        }
        "unifi_get_client_wifi_details" => {
            result_schema = json!({
                "type":"object",
                "properties":{
                    "provenance":{
                        "type":"object",
                        "properties":{
                            "endpoint":{"type":"string","const":"/stat/sta"},
                            "kind":{"type":"string","const":"current_client"}
                        },
                        "required":["endpoint","kind"]
                    },
                    "snr":{"type":"integer"},
                    "retry_percentage":{"type":"number"},
                    "band":{"type":"string"}
                },
                "required":["provenance"],
                "additionalProperties":true
            });
        }
        _ => {}
    }
    json!({
        "type": "object",
        "properties": {
            "result": result_schema,
            "resultKind": {
                "type": "string",
                "enum": ["object", "array", "string", "number", "boolean", "null"]
            },
            "itemCount": {
                "type": "integer",
                "minimum": 0,
                "description": "Number of records in the returned array, data array or items array, if present. Not an upstream total."
            }
        },
        "required": ["result", "resultKind"],
        "additionalProperties": false
    })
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
