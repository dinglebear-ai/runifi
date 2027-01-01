#[path = "support/harness.rs"]
mod support;

use serde_json::json;
use support::{CaptureServer, SequenceCaptureServer, test_config};
use unifi::actions::{ActionDispatcher, ActionRequest};

#[tokio::test]
async fn connector_path_rejects_non_integration_prefix() {
    let dispatcher = ActionDispatcher::new_for_test(test_config("https://gateway.local"));
    let result = dispatcher
        .execute(ActionRequest {
            action: "official_connector_get".into(),
            params: json!({"id": "console-1", "path": "/proxy/network/api/s/default/stat/sta"}),
        })
        .await;
    let message = result.unwrap_err().to_string();
    assert!(message.contains("connector path is outside"));
}

#[test]
fn existing_clients_action_is_internal() {
    let cap = unifi::capabilities::find_capability("clients").expect("clients capability");
    assert_eq!(cap.path.as_deref(), Some("/stat/sta"));
}

#[tokio::test]
async fn official_list_clients_sends_expected_get_request() {
    let server = CaptureServer::spawn(200, r#"{"items":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "official_list_clients".into(),
            params: json!({"siteId": "site-1", "query": {"limit": 1}}),
        })
        .await
        .expect("official list clients should succeed");

    let request = server.request();
    assert!(
        request
            .starts_with("get /proxy/network/integration/v1/sites/site-1/clients?limit=1 http/1.1")
    );
    assert!(request.contains("x-api-key: test-key"));
}

#[tokio::test]
async fn official_list_clients_resolves_configured_site_id() {
    let server = SequenceCaptureServer::spawn(vec![
        (
            200,
            r#"{"data":[{"id":"site-1","internalReference":"default","name":"Default"}]}"#,
        ),
        (200, r#"{"items":[]}"#),
    ]);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "official_list_clients".into(),
            params: json!({"query": {"limit": 1}}),
        })
        .await
        .expect("official list clients should resolve the configured site");

    let requests = server.requests();
    assert_eq!(requests.len(), 2);
    assert!(requests[0].starts_with("get /proxy/network/integration/v1/sites http/1.1"));
    assert!(
        requests[1]
            .starts_with("get /proxy/network/integration/v1/sites/site-1/clients?limit=1 http/1.1")
    );
}

#[tokio::test]
async fn official_create_network_sends_body() {
    let server = CaptureServer::spawn(201, r#"{"id":"network-1"}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "official_create_network".into(),
            params: json!({"siteId": "site-1", "body": {"name": "IoT"}}),
        })
        .await
        .expect("official create network should succeed");

    let request = server.request();
    assert!(request.starts_with("post /proxy/network/integration/v1/sites/site-1/networks "));
    assert!(request.contains(r#""name":"iot""#));
}

#[tokio::test]
async fn official_path_params_accept_numbers_and_encode_segments() {
    let server = CaptureServer::spawn(200, r#"{"ok":true}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "official_get_network_details".into(),
            params: json!({"siteId": "site-1", "networkId": "net/a?b"}),
        })
        .await
        .expect("encoded network details should succeed");

    let request = server.request();
    assert!(
        request.starts_with("get /proxy/network/integration/v1/sites/site-1/networks/net%2fa%3fb ")
    );

    let server = CaptureServer::spawn(200, r#"{"ok":true}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));
    dispatcher
        .execute(ActionRequest {
            action: "official_execute_port_action".into(),
            params: json!({
                "siteId": "site-1",
                "deviceId": "device-1",
                "portIdx": 1,
                "body": {"action": "cycle-poe"}
            }),
        })
        .await
        .expect("numeric port path parameter should succeed");

    let request = server.request();
    assert!(request.starts_with(
        "post /proxy/network/integration/v1/sites/site-1/devices/device-1/interfaces/ports/1/actions "
    ));
}

#[tokio::test]
async fn official_connector_get_allows_integration_proxy_path() {
    let server = CaptureServer::spawn(200, r#"{"ok":true}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "official_connector_get".into(),
            params: json!({
                "id": "console-1",
                "path": "/proxy/network/integration/v1/sites"
            }),
        })
        .await
        .expect("connector get should allow integration proxy path");

    let request = server.request();
    assert!(request.starts_with(
        "get /proxy/network/integration/v1/connector/consoles/console-1/proxy/network/integration/v1/sites "
    ));
}

#[tokio::test]
async fn http_query_must_be_object() {
    let dispatcher = ActionDispatcher::new_for_test(test_config("https://gateway.local"));
    let result = dispatcher
        .execute(ActionRequest {
            action: "official_list_clients".into(),
            params: json!({"siteId": "site-1", "query": "limit=1"}),
        })
        .await;
    let message = result.unwrap_err().to_string();
    assert!(message.contains("query must be a JSON object"));
}

#[tokio::test]
async fn hybrid_defaults_to_internal_without_site_id() {
    let dispatcher = ActionDispatcher::new_for_test(test_config("https://gateway.local"));
    let result = dispatcher
        .execute(ActionRequest {
            action: "list_clients".into(),
            params: json!({}),
        })
        .await;
    let message = result.unwrap_err().to_string();
    assert!(message.contains("/proxy/network/api/s/default/stat/sta"));
}

#[tokio::test]
async fn hybrid_list_networks_defaults_to_registered_internal_action() {
    let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "list_networks".into(),
            params: json!({"prefer": "internal"}),
        })
        .await
        .expect("list_networks should resolve to an existing internal action");

    let request = server.request();
    assert!(request.starts_with("get /proxy/network/api/s/default/rest/networkconf "));
}

#[tokio::test]
async fn events_action_calls_rest_event_and_applies_limit() {
    let server = CaptureServer::spawn(200, r#"{"data":[{"id":1},{"id":2}]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    let result = dispatcher
        .execute(ActionRequest {
            action: "events".into(),
            params: json!({"limit": 1}),
        })
        .await
        .expect("events should succeed");

    let request = server.request();
    assert!(request.starts_with("post /proxy/network/v2/api/site/default/system-log/all "));
    assert!(request.contains("{}"));
    assert_eq!(result["data"].as_array().expect("data").len(), 1);
}

#[tokio::test]
async fn generated_internal_v2_action_uses_v2_site_prefix() {
    let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "unifi_list_acl_rules".into(),
            params: json!({}),
        })
        .await
        .expect("v2 internal action should succeed");

    let request = server.request();
    assert!(request.starts_with("get /proxy/network/v2/api/site/default/acl-rules "));
}

#[tokio::test]
async fn internal_read_post_actions_default_empty_body() {
    let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "unifi_list_events".into(),
            params: json!({}),
        })
        .await
        .expect("read POST action should succeed without caller body");

    let request = server.request();
    assert!(request.starts_with("post /proxy/network/v2/api/site/default/system-log/all "));
    assert!(request.contains("{}"));
}

#[tokio::test]
async fn client_sessions_defaults_to_time_range_body() {
    let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "unifi_get_client_sessions".into(),
            params: json!({}),
        })
        .await
        .expect("client sessions should supply a default time range");

    let request = server.request();
    assert!(request.starts_with("post /proxy/network/api/s/default/stat/session "));
    assert!(request.contains(r#""start":"#));
    assert!(request.contains(r#""end":"#));
}

#[tokio::test]
async fn gateway_settings_uses_existing_mgmt_setting_endpoint() {
    let server = CaptureServer::spawn(200, r#"{"data":[{"key":"mgmt"}]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "unifi_get_gateway_settings".into(),
            params: json!({}),
        })
        .await
        .expect("gateway settings should use the controller's mgmt setting endpoint");

    let request = server.request();
    assert!(request.starts_with("get /proxy/network/api/s/default/get/setting/mgmt "));
}

#[tokio::test]
async fn ips_events_use_security_system_log_fallback() {
    let server = CaptureServer::spawn(
        200,
        r#"{"data":[{"id":1,"category":"SECURITY"},{"id":2,"category":"CLIENT_DEVICES"}]}"#,
    );
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    let result = dispatcher
        .execute(ActionRequest {
            action: "unifi_get_ips_events".into(),
            params: json!({}),
        })
        .await
        .expect("IPS events should use security system-log events");

    let request = server.request();
    assert!(request.starts_with("post /proxy/network/v2/api/site/default/system-log/all "));
    assert_eq!(result["data"].as_array().expect("data").len(), 1);
}

#[tokio::test]
async fn traffic_flow_statistics_falls_back_to_traffic_flows_search() {
    let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "unifi_get_traffic_flow_statistics".into(),
            params: json!({}),
        })
        .await
        .expect("traffic flow statistics should use the working traffic-flows search");

    let request = server.request();
    assert!(request.starts_with("post /proxy/network/v2/api/site/default/traffic-flows "));
    assert!(request.contains("{}"));
}

#[tokio::test]
async fn firewall_ordering_accepts_single_zone_convenience_query() {
    let server = CaptureServer::spawn(200, r#"{"orderedFirewallPolicyIds":[]}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    dispatcher
        .execute(ActionRequest {
            action: "official_get_firewall_policy_ordering".into(),
            params: json!({"siteId": "site-1", "query": {"firewallZoneId": "zone-1"}}),
        })
        .await
        .expect("firewall ordering should expand a single zone query");

    let request = server.request();
    assert!(
        request.starts_with(
            "get /proxy/network/integration/v1/sites/site-1/firewall/policies/ordering?"
        )
    );
    assert!(request.contains("sourcefirewallzoneid=zone-1"));
    assert!(request.contains("destinationfirewallzoneid=zone-1"));
}

#[tokio::test]
async fn hybrid_uses_official_when_site_id_is_present() {
    let dispatcher = ActionDispatcher::new_for_test(test_config("https://gateway.local"));
    let result = dispatcher
        .execute(ActionRequest {
            action: "list_clients".into(),
            params: json!({"siteId": "site-1"}),
        })
        .await;
    let message = result.unwrap_err().to_string();
    assert!(message.contains("/proxy/network/integration/v1/sites/site-1/clients"));
}

#[test]
fn all_hybrid_aliases_resolve_to_expected_targets() {
    let cases = [
        ("list_clients", "clients", "official_list_clients"),
        ("list_devices", "devices", "official_list_devices"),
        (
            "list_networks",
            "unifi_list_networks",
            "official_list_networks",
        ),
        ("list_wifi", "wlans", "official_list_wifi"),
        ("get_system_info", "sysinfo", "official_get_info"),
    ];

    for (action, internal, official) in cases {
        let (target, params) = unifi::actions::hybrid::resolve(action, &json!({})).unwrap();
        assert_eq!(target, internal, "{action} should default to internal");
        assert_eq!(params, json!({}));

        let (target, params) =
            unifi::actions::hybrid::resolve(action, &json!({"siteId": "site-1"})).unwrap();
        assert_eq!(target, official, "{action} should use official with siteId");
        assert_eq!(params, json!({"siteId": "site-1"}));

        let (target, params) = unifi::actions::hybrid::resolve(
            action,
            &json!({"siteId": "site-1", "prefer": "internal"}),
        )
        .unwrap();
        assert_eq!(target, internal, "{action} prefer=internal should win");
        assert_eq!(params, json!({"siteId": "site-1"}));
    }
}

#[test]
fn hybrid_preference_validation_is_explicit() {
    let (target, params) =
        unifi::actions::hybrid::resolve("list_clients", &json!({"prefer": "official"})).unwrap();
    assert_eq!(target, "official_list_clients");
    assert_eq!(params, json!({}));

    let message = unifi::actions::hybrid::resolve("list_clients", &json!({"prefer": "maybe"}))
        .unwrap_err()
        .to_string();
    assert!(message.contains("unknown hybrid preference"));
}

#[tokio::test]
async fn expanded_internal_endpoints_send_their_declared_requests() {
    let registry: serde_json::Value =
        serde_json::from_str(include_str!("../data/unifi_internal_endpoint_models.json")).unwrap();
    let rows = registry["tools"].as_array().unwrap();
    for row in &rows[registry["accounted_count"].as_u64().unwrap() as usize..] {
        // Commands have a separate payload-level test.
        if row.get("command").is_some() {
            continue;
        }
        let action = row["action"].as_str().unwrap();
        let path = row["path"].as_str().unwrap();
        let method = row["method"].as_str().unwrap().to_lowercase();
        let mut params = json!({});
        let mut resolved = path.to_owned();
        for part in path.split('{').skip(1) {
            let key = part.split_once('}').unwrap().0;
            let value = if key == "granularity" {
                "daily"
            } else {
                "fixture"
            };
            params[key] = json!(value);
            resolved = resolved.replace(&format!("{{{key}}}"), value);
        }
        if method == "post" || method == "put" {
            params["body"] = json!({"name":"fixture"});
        }
        let expected =
            if path.starts_with("/api/") || path.starts_with("/v2/api/") || path == "/status" {
                resolved
            } else if let Some(suffix) = resolved.strip_prefix("/v2/") {
                format!("/v2/api/site/default/{suffix}")
            } else {
                format!("/api/s/default{resolved}")
            };
        let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
        let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));
        dispatcher
            .execute(ActionRequest {
                action: action.into(),
                params,
            })
            .await
            .unwrap_or_else(|err| panic!("{action}: {err}"));
        let request = server.request();
        assert!(
            request.starts_with(&format!("{method} /proxy/network{expected} ")),
            "{action}: {request}"
        );
    }
}
