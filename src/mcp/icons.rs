//! The pictures apps show for this server and its tools.
//!
//! They are links to the files in `assets/`, so a long tool list stays small.

use rmcp::model::Icon;

const ASSETS: &str = "https://raw.githubusercontent.com/dinglebear-ai/runifi/main/assets";

/// A word in a tool's name, and the picture for it. The first match wins.
const TOOL_ICONS: &[(&str, &str)] = &[
    ("firmware", "circle-arrow-up"),
    ("upgrade", "circle-arrow-up"),
    ("controller_update", "circle-arrow-up"),
    ("nat_rule", "arrow-right-left"),
    ("_tag", "tag"),
    ("ips_", "shield"),
    ("lldp", "network"),
    ("extension", "puzzle"),
    ("matter", "house-plug"),
    ("lookup", "search"),
    ("firewall", "brick-wall"),
    ("acl", "brick-wall"),
    ("zone", "brick-wall"),
    ("port_forward", "arrow-right-left"),
    ("vpn", "lock-keyhole"),
    ("voucher", "ticket"),
    ("hotspot", "ticket"),
    ("guest", "monitor-smartphone"),
    ("dns", "globe"),
    ("content_filter", "funnel"),
    ("backup", "archive-restore"),
    ("radius", "key-round"),
    ("wlan", "wifi"),
    ("wifi", "wifi"),
    ("ssid", "wifi"),
    ("ap_group", "wifi"),
    ("_rf", "wifi"),
    ("rogue", "wifi"),
    ("channel", "wifi"),
    ("traffic", "traffic-cone"),
    ("qos", "traffic-cone"),
    ("dpi", "traffic-cone"),
    ("oon", "traffic-cone"),
    ("client", "monitor-smartphone"),
    ("usergroup", "monitor-smartphone"),
    ("alarm", "bell"),
    ("alert", "bell"),
    ("event", "bell"),
    ("anomal", "bell"),
    ("health", "activity"),
    ("speedtest", "activity"),
    ("stat", "chart-column"),
    ("dashboard", "chart-column"),
    ("route", "route"),
    ("port", "ethernet-port"),
    ("switch", "ethernet-port"),
    ("stack", "ethernet-port"),
    ("outlet", "plug"),
    ("lag", "ethernet-port"),
    ("jumbo", "ethernet-port"),
    ("network", "network"),
    ("wan", "network"),
    ("topology", "network"),
    ("device", "router"),
    ("led", "router"),
    ("site", "building-2"),
    ("countr", "globe"),
    ("connector", "cable"),
    ("setting", "settings"),
    ("snmp", "settings"),
    ("system", "settings"),
    ("info", "info"),
    ("batch", "terminal"),
    ("execute", "terminal"),
    ("tool", "terminal"),
    ("help", "circle-question-mark"),
    ("me", "user"),
];

/// The server's logo. PNG comes first, because every app has to support it.
pub(super) fn server_icons() -> Vec<Icon> {
    vec![
        Icon::new(format!("{ASSETS}/brand/icon-512.png"))
            .with_mime_type("image/png")
            .with_sizes(vec!["512x512".to_owned()]),
        Icon::new(format!("{ASSETS}/brand/icon.svg"))
            .with_mime_type("image/svg+xml")
            .with_sizes(vec!["any".to_owned()]),
    ]
}

/// The picture of one tool, or the server's logo when no word matches.
pub(super) fn tool_icons(name: &str) -> Vec<Icon> {
    let file = TOOL_ICONS
        .iter()
        .find(|(word, _)| name.contains(word))
        .map_or_else(
            || "brand/icon-64.png".to_owned(),
            |(_, icon)| format!("icons/{icon}.png"),
        );
    vec![
        Icon::new(format!("{ASSETS}/{file}"))
            .with_mime_type("image/png")
            .with_sizes(vec!["64x64".to_owned()]),
    ]
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;
