use rmcp::{
    model::CallToolRequestParams,
    service::ServiceExt,
    transport::{ConfigureCommandExt, TokioChildProcess},
};
use serde_json::{Value, json};
use tokio::process::Command;

/// Exercise actual initialize, discovery and calls through isolated stdio MCP.
/// The controller is an inert loopback fixture; no configured network is used.
#[tokio::test]
async fn structured_discovery_and_success_payloads_match() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let controller_url = format!("http://{}", listener.local_addr().unwrap());
    let fixture = axum::Router::new()
        .route(
            "/proxy/network/api/s/default/stat/health",
            axum::routing::get(|| async { axum::Json(json!({"data": [{"subsystem": "lan"}]})) }),
        )
        .route(
            "/proxy/network/integration/v1/info",
            axum::routing::get(|| async { axum::Json(json!({"applicationVersion": "fixture"})) }),
        );
    let fixture_task = tokio::spawn(async move {
        axum::serve(listener, fixture).await.unwrap();
    });
    let temp = tempfile::tempdir().unwrap();
    let (transport, _stderr) =
        TokioChildProcess::builder(Command::new(env!("CARGO_BIN_EXE_runifi")).configure(|cmd| {
            cmd.arg("mcp")
                .env_clear()
                .env("HOME", temp.path())
                .env("UNIFI_URL", controller_url)
                .env("UNIFI_API_KEY", "fixture")
                .env("UNIFI_MCP_NO_AUTH", "true")
                .env("UNIFI_SITE", "default")
                .env("RUST_LOG", "warn")
                .current_dir(temp.path());
        }))
        .spawn()
        .unwrap();
    let client = ().serve(transport).await.unwrap();
    let tools = client.list_tools(Default::default()).await.unwrap();
    assert_eq!(tools.tools.len(), 369);
    for tool in &tools.tools {
        let schema = tool
            .output_schema
            .as_ref()
            .expect("every exposed tool has output schema");
        assert_eq!(schema["type"], "object");
        assert!(schema["properties"]["result"].is_object());
        assert_eq!(schema["required"], json!(["result", "resultKind"]));
    }

    for (name, expected, count) in [
        ("health", json!({"data": [{"subsystem": "lan"}]}), json!(1)),
        (
            "official_get_info",
            json!({"applicationVersion": "fixture"}),
            Value::Null,
        ),
    ] {
        let result = client
            .call_tool(CallToolRequestParams::new(name))
            .await
            .unwrap();
        let serialized = serde_json::to_value(&result).unwrap();
        assert_ne!(result.is_error, Some(true), "{name}: {serialized}");
        let structured = result.structured_content.unwrap();
        assert_eq!(structured["result"], expected);
        assert_eq!(structured["resultKind"], "object");
        assert_eq!(structured["itemCount"], count);
        // Preserve the same JSON payload in the legacy text representation.
        let text = serialized["content"][0]["text"].as_str().unwrap();
        assert_eq!(serde_json::from_str::<Value>(text).unwrap(), expected);
    }

    client.cancel().await.unwrap();
    fixture_task.abort();
}
