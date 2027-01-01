#[path = "support/harness.rs"]
mod support;

use serde_json::json;
use support::{CaptureServer, SequenceCaptureServer, test_config};
use unifi::actions::{ActionDispatcher, ActionRequest};

#[tokio::test]
async fn client_stats_posts_typed_report_request() {
    let server = CaptureServer::spawn(
        200,
        r#"{"data":[{"time":1000,"signal":-60,"tx_retries":2,"wifi_tx_attempts":100}]}"#,
    );
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    let result = dispatcher
        .execute(ActionRequest {
            action: "unifi_get_client_stats".into(),
            params: json!({
                "client_id": "AA:BB:CC:DD:EE:FF",
                "granularity": "5minutes",
                "start": 1000,
                "end": 2000
            }),
        })
        .await
        .expect("client stats should succeed");

    assert_eq!(result["data"][0]["signal"], -60);
    let request = server.request();
    assert!(request.starts_with("post /proxy/network/api/s/default/stat/report/5minutes.user "));
    assert!(request.contains(r#""mac":"aa:bb:cc:dd:ee:ff""#));
    assert!(request.contains(r#""start":1000"#));
    assert!(request.contains(r#""end":2000"#));
    assert!(request.contains(r#""wifi_tx_attempts""#));
}

#[tokio::test]
async fn client_stats_rejects_unknown_granularity_before_network_io() {
    let dispatcher = ActionDispatcher::new_for_test(test_config("https://gateway.local"));
    let error = dispatcher
        .execute(ActionRequest {
            action: "unifi_get_client_stats".into(),
            params: json!({
                "client_id": "aa:bb:cc:dd:ee:ff",
                "granularity": "seconds"
            }),
        })
        .await
        .unwrap_err()
        .to_string();

    assert!(error.contains("granularity"));
    assert!(error.contains("5minutes"));
}

#[tokio::test]
async fn client_wifi_details_filters_the_requested_client() {
    let server = CaptureServer::spawn(
        200,
        r#"{"data":[
            {"mac":"aa:bb:cc:dd:ee:ff","ip":"10.1.0.113","signal":-47,"noise":-96,"tx_rate":576000,"rx_rate":1080000,"channel":36,"radio":"na"},
            {"mac":"11:22:33:44:55:66","ip":"10.1.0.99","signal":-70}
        ]}"#,
    );
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    let result = dispatcher
        .execute(ActionRequest {
            action: "unifi_get_client_wifi_details".into(),
            params: json!({"client_mac": "AA:BB:CC:DD:EE:FF"}),
        })
        .await
        .expect("wifi details should succeed");

    assert_eq!(result["mac"], "aa:bb:cc:dd:ee:ff");
    assert_eq!(result["signal"], -47);
    assert_eq!(result["noise"], -96);
    let request = server.request();
    assert!(request.starts_with("get /proxy/network/api/s/default/stat/sta "));
}

#[tokio::test]
async fn rf_history_correlates_client_samples_events_and_ap_context() {
    let server = SequenceCaptureServer::spawn(vec![
        (
            200,
            r#"{"data":[{
                "mac":"aa:bb:cc:dd:ee:ff",
                "ip":"10.1.0.113",
                "name":"macpoo",
                "ap_mac":"de:ad:be:ef:00:01",
                "signal":-47,
                "noise":-96,
                "satisfaction":100,
                "tx_rate":576000,
                "rx_rate":1080000,
                "tx_retries":119,
                "wifi_tx_attempts":543,
                "wifi_tx_dropped":0,
                "channel":36,
                "channelWidth":80,
                "radio":"na",
                "bssid":"de:ad:be:ef:00:02"
            }]}"#,
        ),
        (
            200,
            r#"{"data":[{
                "time":1000,
                "signal":-60,
                "tx_rate":400000,
                "rx_rate":800000,
                "satisfaction":96,
                "tx_retries":4,
                "tx_packets":100,
                "rx_packets":120,
                "wifi_tx_attempts":105,
                "wifi_tx_dropped":1,
                "radio_protocol_most_common":"ax",
                "na-signal":-60,
                "x-set-ap_macs":["de:ad:be:ef:00:01"]
            }]}"#,
        ),
        (
            200,
            r#"{"data":[{
                "timestamp":1500,
                "event":"CLIENT_DISCONNECTED_WIRELESS",
                "category":"CLIENT_DEVICES",
                "severity":"LOW",
                "title_raw":"WiFi Client Disconnected",
                "parameters":{
                    "CLIENT":{"id":"aa:bb:cc:dd:ee:ff","ip":"10.1.0.113","name":"macpoo"},
                    "DEVICE":{"id":"de:ad:be:ef:00:01","name":"Axilla"},
                    "CHANNEL":{"name":"36"},
                    "RADIO_BAND":{"name":"na"},
                    "SIGNAL_STRENGTH":{"name":"-65"}
                }
            }],"total_page_count":1}"#,
        ),
        (
            200,
            r#"{"data":[{
                "mac":"de:ad:be:ef:00:01",
                "name":"Axilla",
                "model":"U7-Pro",
                "radio_table_stats":[{
                    "radio":"na",
                    "channel":36,
                    "channel_width":80,
                    "cu_total":6,
                    "num_sta":12,
                    "tx_retry":8
                }]
            }]}"#,
        ),
    ]);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    let result = dispatcher
        .execute(ActionRequest {
            action: "get_client_rf_history".into(),
            params: json!({
                "client_mac": "aa:bb:cc:dd:ee:ff",
                "start": 0,
                "end": 2000,
                "granularity": "hourly"
            }),
        })
        .await
        .expect("RF history should succeed");

    assert_eq!(result["client"]["mac"], "aa:bb:cc:dd:ee:ff");
    assert_eq!(result["current"]["signal"], -47);
    assert_eq!(result["current"]["snr"], 49);
    assert_eq!(result["ap_context"]["name"], "Axilla");
    assert_eq!(result["ap_context"]["channel_utilization"], 6);

    let timeline = result["timeline"].as_array().expect("timeline");
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0]["kind"], "client_sample");
    assert_eq!(timeline[0]["timestamp"], 1000);
    assert_eq!(
        timeline[0]["provenance"]["endpoint"],
        "/stat/report/hourly.user"
    );
    assert_eq!(timeline[1]["kind"], "wifi_event");
    assert_eq!(timeline[1]["timestamp"], 1500);
    assert_eq!(timeline[1]["ap"]["name"], "Axilla");

    let requests = server.requests();
    assert_eq!(requests.len(), 4);
    assert!(requests[0].starts_with("get /proxy/network/api/s/default/stat/sta "));
    assert!(requests[1].starts_with("post /proxy/network/api/s/default/stat/report/hourly.user "));
    assert!(requests[2].starts_with("post /proxy/network/v2/api/site/default/system-log/all "));
    assert!(requests[3].starts_with("get /proxy/network/api/s/default/stat/device "));
}

#[tokio::test]
async fn rf_history_paginates_system_log_events() {
    let server = SequenceCaptureServer::spawn(vec![
        (
            200,
            r#"{"data":[{"mac":"aa:bb:cc:dd:ee:ff","ip":"10.1.0.113","ap_mac":"de:ad:be:ef:00:01"}]}"#,
        ),
        (200, r#"{"data":[]}"#),
        (
            200,
            r#"{"data":[{"timestamp":1000,"event":"CLIENT_CONNECTED_WIRELESS","parameters":{"CLIENT":{"id":"aa:bb:cc:dd:ee:ff"}}}],"total_page_count":2}"#,
        ),
        (
            200,
            r#"{"data":[{"timestamp":1500,"event":"CLIENT_DISCONNECTED_WIRELESS","parameters":{"CLIENT":{"id":"aa:bb:cc:dd:ee:ff"}}}],"total_page_count":2}"#,
        ),
        (200, r#"{"data":[]}"#),
    ]);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));

    let result = dispatcher
        .execute(ActionRequest {
            action: "get_client_rf_history".into(),
            params: json!({
                "client_mac": "aa:bb:cc:dd:ee:ff",
                "start": 0,
                "end": 2000,
                "granularity": "hourly"
            }),
        })
        .await
        .expect("RF history pagination should succeed");

    let timeline = result["timeline"].as_array().expect("timeline");
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0]["timestamp"], 1000);
    assert_eq!(timeline[1]["timestamp"], 1500);
    assert!(result["warnings"].as_array().expect("warnings").is_empty());

    let requests = server.requests();
    assert_eq!(requests.len(), 5);
    assert!(requests[2].contains(r#""pagenumber":0"#));
    assert!(requests[3].contains(r#""pagenumber":1"#));
}

#[tokio::test]
async fn expanded_routes_cover_site_global_legacy_and_mutation_paths() {
    for (action, params, expected) in [
        ("unifi_list_sites", json!({}), "get /api/self/sites"),
        (
            "unifi_get_stats_source",
            json!({}),
            "get /v2/api/stats/source",
        ),
        (
            "unifi_list_active_clients",
            json!({}),
            "get /v2/api/site/default/clients/active",
        ),
        (
            "unifi_get_wan_isp_status",
            json!({"wan_id":"wan1"}),
            "get /v2/api/site/default/wan/wan1/isp-status",
        ),
        (
            "unifi_list_guests",
            json!({"body":{"within":12}}),
            "post /api/s/default/stat/guest",
        ),
        (
            "unifi_update_network",
            json!({"config_id":"net1","body":{"name":"fixture"}}),
            "put /api/s/default/rest/networkconf/net1",
        ),
        (
            "unifi_update_firewall_policy",
            json!({"policy_id":"p1","body":{"enabled":false}}),
            "put /v2/api/site/default/firewall-policies/p1",
        ),
        (
            "unifi_delete_nat_rule",
            json!({"rule_id":"r1"}),
            "delete /v2/api/site/default/nat/r1",
        ),
    ] {
        for legacy in [true, false] {
            let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
            let mut cfg = test_config(server.url());
            cfg.legacy = legacy;
            ActionDispatcher::new_for_test(cfg)
                .execute(ActionRequest {
                    action: action.into(),
                    params: params.clone(),
                })
                .await
                .unwrap();
            let (method, path) = expected.split_once(' ').unwrap();
            let prefix = if legacy { "" } else { "/proxy/network" };
            let request = server.request();
            assert!(
                request.starts_with(&format!("{method} {prefix}{path} http/1.1")),
                "{action}: {request}"
            );
        }
    }
}

#[tokio::test]
async fn station_commands_bind_the_action_and_reject_conflicts() {
    let server = CaptureServer::spawn(200, r#"{"meta":{"rc":"ok"}}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));
    for params in [
        json!({}),
        json!({"mac":"aa:bb:cc:dd:ee:ff","body":{"cmd":"unblock-sta"}}),
        json!({"mac":"a","body":{"mac":"b"}}),
    ] {
        let err = dispatcher
            .execute(ActionRequest {
                action: "unifi_block_client".into(),
                params,
            })
            .await
            .unwrap_err();
        assert!(err.to_string().contains("command"));
    }
    dispatcher
        .execute(ActionRequest {
            action: "unifi_block_client".into(),
            params: json!({"mac":"aa:bb:cc:dd:ee:ff"}),
        })
        .await
        .unwrap();
    let request = server.request();
    assert!(request.starts_with("post /proxy/network/api/s/default/cmd/stamgr "));
    let body: serde_json::Value =
        serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body, json!({"cmd":"block-sta","mac":"aa:bb:cc:dd:ee:ff"}));
}

#[tokio::test]
async fn bulk_guest_removal_requires_filter_and_propagates_controller_rejection() {
    let server = CaptureServer::spawn(200, r#"{"meta":{"rc":"error","msg":"rejected"}}"#);
    let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));
    for (params, reason) in [
        (json!({"siteId":"s"}), "filter"),
        (json!({"siteId":"s","query":{"filter":"  "}}), "filter"),
        (json!({"siteId":"s","query":{"filter":"test"}}), "rejected"),
    ] {
        let err = dispatcher
            .execute(ActionRequest {
                action: "official_unauthorize_guests".into(),
                params,
            })
            .await
            .unwrap_err();
        assert!(err.to_string().contains(reason), "{err}");
    }
    assert!(
        server.request().starts_with(
            "delete /proxy/network/integration/v1/sites/s/hotspot/guests?filter=test "
        )
    );
}

#[tokio::test]
async fn every_command_sends_only_its_declared_verb() {
    use unifi::capabilities::{
        all_capabilities,
        internal_network::{command, command_fields},
    };
    for cap in all_capabilities() {
        let Some(cmd) = command(&cap.action) else {
            continue;
        };
        let mut params = json!({});
        for key in command_fields(cmd) {
            params[*key] = match *key {
                "macs" => json!(["aa:bb:cc:dd:ee:ff"]),
                "mac" => json!("aa:bb:cc:dd:ee:ff"),
                "port_idx" | "expire" | "minutes" => json!(1),
                _ => json!("fixture"),
            };
        }
        let server = CaptureServer::spawn(200, r#"{"meta":{"rc":"ok"}}"#);
        let dispatcher = ActionDispatcher::new_for_test(test_config(server.url()));
        dispatcher
            .execute(ActionRequest {
                action: cap.action.clone(),
                params,
            })
            .await
            .unwrap();
        let req = server.request();
        let expected = format!(
            "post /proxy/network/api/s/default{} ",
            cap.path.as_ref().unwrap()
        );
        assert!(req.starts_with(&expected), "{req}");
        let body: serde_json::Value =
            serde_json::from_str(req.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(body["cmd"], cmd);
    }
}

#[tokio::test]
async fn every_official_route_dispatches_the_documented_method_and_path() {
    use unifi::capabilities::official_network::action_name;
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("../data/unifi_official_network_v11_1_69.json")).unwrap();
    for row in spec["operations"].as_array().unwrap() {
        let action = action_name(row["operation_id"].as_str().unwrap());
        let server = CaptureServer::spawn(200, r#"{"data":[]}"#);
        let method = row["method"].as_str().unwrap().to_lowercase();
        let template = row["path"].as_str().unwrap();
        let mut expected = template.to_owned();
        let mut params = json!({});
        for part in template.split('{').skip(1) {
            let key = part.split_once('}').unwrap().0;
            params[key] = json!("fixture");
            expected = expected.replace(&format!("{{{key}}}"), "fixture");
        }
        if template.contains("*path") {
            let path = "/proxy/network/integration/v1/sites";
            params["path"] = json!(path);
            expected = expected.replace("*path", path.trim_start_matches('/'));
        }
        if action == "official_unauthorize_guests" {
            params["query"] = json!({"filter":"test"});
        }
        if action == "official_get_firewall_policy_ordering" {
            params["query"] = json!({"sourceFirewallZoneId":"a","destinationFirewallZoneId":"b"});
        }
        if method != "get" && method != "delete" {
            params["body"] = json!({"name":"test"});
        }
        ActionDispatcher::new_for_test(test_config(server.url()))
            .execute(ActionRequest {
                action: action.clone(),
                params,
            })
            .await
            .unwrap_or_else(|e| panic!("{action}: {e}"));
        let request = server.request();
        let route = request
            .split(['?', ' '])
            .take(2)
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            route,
            format!(
                "{method} /proxy/network/integration{}",
                expected.to_lowercase()
            ),
            "{action}"
        );
    }
}
