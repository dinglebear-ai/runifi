use super::*;

#[test]
fn current_address_beats_stale_lease() {
    let clients = json!([
        {"last_ip":"10.0.0.1","ip":"10.0.0.2","_id":"old"},
        {"ip":"10.0.0.1","_id":"new"}
    ]);
    assert_eq!(find_client(&clients, "10.0.0.1").unwrap()["_id"], "new");
}

#[test]
fn client_identity_takes_precedence_over_reused_ip() {
    let ip = "10.0.0.1";
    let mac = "aa:bb:cc:dd:ee:ff";
    let different = json!({"parameters":{"CLIENT":{"id":"11:22:33:44:55:66", "ip":ip}}});
    assert!(!event_matches_client(&different, mac, Some(ip)));
    assert!(event_matches_client(&json!({"ip":ip}), mac, Some(ip)));
    assert!(event_matches_client(
        &json!({"mac":"AABBCCDDEEFF","ip":"10.0.0.2"}),
        mac,
        Some(ip)
    ));
}

#[test]
fn radio_selection_rejects_different_bands_and_channels() {
    let device = json!({"radio_table_stats":[
        {"radio":"ng","channel":5, "cu_total":10},
        {"radio":"6e","channel":9, "cu_total":15},
        {"radio":"6e","channel":5, "cu_total":20}
    ]});
    let client = json!({"radio":"6e","channel":5});
    assert_eq!(
        normalize_ap_context(&device, Some(&client))["channel_utilization"],
        20
    );
}

#[test]
fn bad_timestamp_is_not_a_default_range() {
    for params in [json!({"start":-1}), json!({"end":"bad"})] {
        assert!(TimeRange::from_params(&params, DurationPreset::Hourly).is_err());
    }
}

#[test]
fn twelve_hex_characters_in_arbitrary_text_are_not_a_mac() {
    assert!(!looks_like_mac("xyzAABBCCDDEEFF"));
    assert!(looks_like_mac("aabb.ccdd.eeff"));
    assert!(looks_like_mac("AA-BB-CC-DD-EE-FF"));
}

#[test]
fn legacy_report_fields_and_query_are_preserved() {
    let (params, query) = normalize_stats_params(&json!({
        "granularity": "5minutes",
        "body": {"mac":"aabbccddeeff","attrs":["time","signal"],"start":10,"end":20},
        "query":{"extra":"value"}
    }))
    .unwrap();
    assert_eq!(params["client_id"], "aabbccddeeff");
    assert_eq!(params["attrs"], json!(["time", "signal"]));
    assert_eq!(query.unwrap(), json!({"extra":"value"}));
    let range = TimeRange::from_params(&params, DurationPreset::Hourly).unwrap();
    assert_eq!((range.start, range.end), (10, 20));
}

#[test]
fn duplicate_or_invalid_report_fields_are_rejected() {
    for params in [
        json!({"client_id":"aabbccddeeff","body":{"mac":"112233445566"}}),
        json!({"client_id":"aabbccddeeff","start":10,"body":{"start":20}}),
        json!({"body":{"mac":"aabbccddeeff","attrs": "time"}}),
        json!({"body":{"mac":false}}),
        json!({"query":false}),
        json!({"body":false}),
    ] {
        assert!(normalize_stats_params(&params).is_err(), "{params}");
    }
}

#[test]
fn legacy_query_fields_are_promoted_to_report_body() {
    let (params, query) = normalize_stats_params(&json!({
        "query":{"mac":"aabbccddeeff","attrs":["time"],"start":"100","end":"200"}
    }))
    .unwrap();
    assert_eq!(params["client_id"], "aabbccddeeff");
    assert_eq!(params["attrs"], json!(["time"]));
    assert!(query.is_none());
    let range = TimeRange::from_params(&params, DurationPreset::Hourly).unwrap();
    assert_eq!((range.start, range.end), (100, 200));
}
