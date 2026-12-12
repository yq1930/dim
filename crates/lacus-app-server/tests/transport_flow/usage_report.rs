//! `session.usage.report`: the model calls every line of a Session recorded,
//! summed from the `model/usage` facts those lines committed.
use super::*;
use axum::{Json, Router, routing::post};
use std::{path::Path, process::Stdio};

const ANSWER: &str = "done";

/// A stub Anthropic provider: one text block and the usage of each request.
async fn messages(Json(_body): Json<Value>) -> impl axum::response::IntoResponse {
    let events = [
        (
            "message_start",
            json!({"type":"message_start","message":{"id":"msg_fixture","type":"message","role":"assistant","model":"fixture","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":11,"output_tokens":1}}}),
        ),
        (
            "content_block_start",
            json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
        ),
        (
            "content_block_delta",
            json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":ANSWER}}),
        ),
        (
            "content_block_stop",
            json!({"type":"content_block_stop","index":0}),
        ),
        (
            "message_delta",
            json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":2}}),
        ),
        ("message_stop", json!({"type":"message_stop"})),
    ];
    let payload: String = events
        .iter()
        .map(|(event, data)| format!("event: {event}\ndata: {data}\n\n"))
        .collect();
    (
        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
        payload,
    )
}

struct Server {
    child: tokio::process::Child,
    socket: std::path::PathBuf,
}

/// Runs the binary with `configuration` as its development model profile.
async fn launch(directory: &Path, configuration: &Path) -> Server {
    let socket = directory.join("ipc/server.sock");
    let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_lacus-app-server"))
        .args([
            "--model-config",
            configuration.to_str().unwrap(),
            "--unix",
            socket.to_str().unwrap(),
            "--no-ws",
            "--home",
            directory.join("state").to_str().unwrap(),
        ])
        .env("HOME", directory)
        .current_dir(directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).await.unwrap();
    assert!(!line.is_empty(), "server startup failed");
    Server { child, socket }
}

async fn connect(server: &Server) -> Client {
    let mut client = Client {
        transport: Transport::Unix(BufReader::new(
            UnixStream::connect(&server.socket).await.unwrap(),
        )),
        id: 0,
        notices: vec![],
        instance: Value::Null,
        features: Value::Null,
    };
    assert_ok(
        &client
            .rpc("hello", json!({"protocolVersion":3,"clientKind":"other"}))
            .await,
    );
    client
}

/// A temporary directory under `/tmp`, as the other binary flows use.
fn directory(name: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let directory = std::path::PathBuf::from("/tmp")
        .join(format!("lacus-{name}-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(directory.join("home")).unwrap();
    std::fs::set_permissions(
        directory.join("home"),
        std::fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    directory
}

/// Submits one turn and requires that it completed.
async fn turn(client: &mut Client, session: &Value, text: &str) {
    assert_ok(
        &client
            .rpc(
                "session.submit",
                json!({"sessionId":session,"branchId":"main","text":text}),
            )
            .await,
    );
    assert_ok(
        &client
            .rpc(
                "session.idle",
                json!({"sessionId":session,"branchId":"main"}),
            )
            .await,
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_reports_the_usage_its_lines_recorded() {
    tokio::time::timeout(Duration::from_secs(120), async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = listener.local_addr().unwrap();
        let app = Router::new().route("/v1/messages", post(messages));
        let _http = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let directory = directory("usage-report");
        let configuration = directory.join("model.json");
        std::fs::write(
            &configuration,
            serde_json::to_vec(&json!({
                "defaultModel":{"providerId":"local","modelId":"test-model"},
                "providers":[
                    {"id":"local","kind":"anthropic","baseUrl":format!("http://{endpoint}"),
                        "headers":{"x-api-key":"native-secret"},
                        "models":[{"id":"test-model","contextWindow":32_000,"maxOutputTokens":4_096,
                            "config":{"maxTokens":4096}}]}
                ]
            }))
            .unwrap(),
        )
        .unwrap();
        let mut server = launch(&directory, &configuration).await;
        let mut client = connect(&server).await;

        let created = client
            .rpc("session.create", json!({"cwd":directory,"tools":[]}))
            .await;
        assert_ok(&created);
        let session = created["result"]["sessionId"].clone();
        turn(&mut client, &session, "hello").await;
        turn(&mut client, &session, "again").await;

        let methods = client
            .rpc("session.methods", json!({"sessionId":session}))
            .await;
        assert_ok(&methods);
        assert!(
            methods["result"]["methods"]
                .as_array()
                .unwrap()
                .iter()
                .any(|method| method["name"] == "session.usage.report"),
            "{methods}"
        );

        let history = client
            .rpc(
                "session.history",
                json!({"sessionId":session,"branchId":"main"}),
            )
            .await;
        assert_ok(&history);
        let mut calls = 0;
        let (mut prompt, mut completion, mut total) = (0., 0., 0.);
        for event in history["result"]["events"].as_array().unwrap() {
            if event["type"] != "model" || event["name"] != "usage" {
                continue;
            }
            calls += 1;
            prompt += event["data"]["usage"]["promptTokens"].as_f64().unwrap();
            completion += event["data"]["usage"]["completionTokens"].as_f64().unwrap();
            total += event["data"]["usage"]["totalTokens"].as_f64().unwrap();
        }
        assert!(calls > 0, "{history}");

        let report = client
            .rpc("session.usage.report", json!({"sessionId":session}))
            .await;
        assert_ok(&report);
        assert_eq!(report["result"]["calls"], json!(calls), "{report}");
        assert_eq!(report["result"]["promptTokens"].as_f64(), Some(prompt));
        assert_eq!(
            report["result"]["completionTokens"].as_f64(),
            Some(completion)
        );
        assert_eq!(report["result"]["totalTokens"].as_f64(), Some(total));
        let branches = report["result"]["branches"].as_array().unwrap();
        assert_eq!(branches.len(), 1, "{report}");
        assert_eq!(branches[0]["branchId"], "main");
        assert_eq!(branches[0]["calls"], json!(calls));

        let _ = server.child.kill().await;
    })
    .await
    .expect("the flow finished");
}
