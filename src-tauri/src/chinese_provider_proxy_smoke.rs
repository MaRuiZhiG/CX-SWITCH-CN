use crate::chinese_provider::{ChineseProviderConfig, ChineseProviderType};
use crate::database::Database;
use crate::proxy::server::ProxyServer;
use crate::proxy::ProxyConfig;
use rusqlite::params;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Duration as StdDuration;

#[derive(Debug)]
struct CapturedRequest {
    method: String,
    path: String,
    headers: String,
    body: String,
}

fn config_with_base_url(base_url: String, api_key: &str) -> ChineseProviderConfig {
    ChineseProviderConfig {
        name: "DeepSeek Smoke".to_string(),
        provider_type: ChineseProviderType::Deepseek,
        api_key: api_key.to_string(),
        secret_key: None,
        base_url,
        models: vec!["deepseek-chat".to_string()],
        default_model: "deepseek-chat".to_string(),
        region: None,
    }
}

fn unused_local_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind free port probe");
    listener.local_addr().expect("free port addr").port()
}

fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}

fn content_length(headers: &str) -> usize {
    headers
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse().ok()
            } else {
                None
            }
        })
        .unwrap_or(0)
}

fn read_request(stream: &mut TcpStream) -> CapturedRequest {
    stream
        .set_read_timeout(Some(StdDuration::from_secs(5)))
        .expect("set read timeout");

    let mut buffer = Vec::new();
    let mut temp = [0_u8; 4096];
    loop {
        let read = stream.read(&mut temp).expect("read request");
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&temp[..read]);

        if let Some(header_end) = find_header_end(&buffer) {
            let headers = String::from_utf8_lossy(&buffer[..header_end]).to_string();
            let expected_body_len = content_length(&headers);
            if buffer.len() >= header_end + 4 + expected_body_len {
                break;
            }
        }
    }

    let header_end = find_header_end(&buffer).expect("request headers complete");
    let headers = String::from_utf8_lossy(&buffer[..header_end]).to_string();
    let body_len = content_length(&headers);
    let body_start = header_end + 4;
    let body_end = body_start + body_len;
    let body = String::from_utf8_lossy(&buffer[body_start..body_end]).to_string();

    let first_line = headers.lines().next().expect("request line");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();

    CapturedRequest {
        method,
        path,
        headers,
        body,
    }
}

fn spawn_openai_chat_server(
    status: &'static str,
    body: &'static str,
) -> (String, Receiver<CapturedRequest>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind upstream server");
    let address = listener.local_addr().expect("upstream addr");
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept upstream request");
        let request = read_request(&mut stream);
        tx.send(request).expect("send captured request");

        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.as_bytes().len()
        );
        stream
            .write_all(response.as_bytes())
            .expect("write upstream response");
    });

    (format!("http://{address}"), rx)
}

fn chat_completion_body() -> &'static str {
    r#"{"id":"chatcmpl-smoke","object":"chat.completion","created":0,"model":"deepseek-chat","choices":[{"index":0,"message":{"role":"assistant","content":"pong"},"finish_reason":"stop"}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2}}"#
}

fn proxy_config(port: u16) -> ProxyConfig {
    ProxyConfig {
        listen_address: "127.0.0.1".to_string(),
        listen_port: port,
        enable_logging: false,
        max_retries: 0,
        request_timeout: 5,
        streaming_first_byte_timeout: 5,
        streaming_idle_timeout: 5,
        non_streaming_timeout: 5,
        live_takeover_active: false,
    }
}

fn assert_chinese_provider_table_excludes_secret(db: &Database, provider_id: &str, secret: &str) {
    let conn = db.conn.lock().expect("db lock");
    let row_payload: String = conn
        .query_row(
            "SELECT id || name || provider_type || base_url || models_json || default_model || COALESCE(region, '') || status || is_enabled || priority || created_at || updated_at || COALESCE(last_tested_at, '') || COALESCE(last_test_latency_ms, '') || secret_ref
             FROM chinese_providers WHERE id = ?1",
            params![provider_id],
            |row| row.get(0),
        )
        .expect("provider row payload");

    assert!(!row_payload.contains(secret));
}

async fn start_proxy(db: Arc<Database>) -> ProxyServer {
    let server = ProxyServer::new(proxy_config(unused_local_port()), db, None);
    server.start().await.expect("start proxy");
    server
}

#[tokio::test]
async fn chinese_provider_proxy_smoke_claude_bridge_forwards_openai_chat() {
    let (base_url, request_rx) = spawn_openai_chat_server("200 OK", chat_completion_body());
    let db = Arc::new(Database::memory().expect("memory db"));
    let provider = db
        .add_chinese_provider(config_with_base_url(base_url, "sk-cn-secret"))
        .expect("add chinese provider");
    let binding = db
        .sync_chinese_provider_to_proxy(&provider.id, "claude")
        .expect("sync claude proxy");
    db.set_current_provider("claude", &binding.proxy_provider_id)
        .expect("set current claude provider");

    let server = start_proxy(db.clone()).await;
    let status = server.get_status().await;
    let response = reqwest::Client::new()
        .post(format!(
            "http://{}:{}/v1/messages",
            status.address, status.port
        ))
        .json(&json!({
            "model": "deepseek-chat",
            "max_tokens": 32,
            "stream": false,
            "messages": [{"role": "user", "content": "hello"}]
        }))
        .send()
        .await
        .expect("send claude proxy request");
    let status_code = response.status();
    let response_body = response.text().await.expect("proxy response body");
    server.stop().await.expect("stop proxy");

    assert!(status_code.is_success(), "proxy response: {response_body}");
    assert!(response_body.contains("pong"));

    let request = request_rx
        .recv_timeout(StdDuration::from_secs(2))
        .expect("upstream request captured");
    let upstream_body: Value = serde_json::from_str(&request.body).expect("upstream body json");
    let lower_headers = request.headers.to_ascii_lowercase();

    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/v1/chat/completions");
    assert!(lower_headers.contains("authorization: bearer sk-cn-secret"));
    assert_eq!(upstream_body["model"], "deepseek-chat");
    assert_eq!(upstream_body["messages"][0]["role"], "user");
    assert_chinese_provider_table_excludes_secret(&db, &provider.id, "sk-cn-secret");
}

#[tokio::test]
async fn chinese_provider_proxy_smoke_codex_bridge_forwards_openai_chat() {
    let (base_url, request_rx) = spawn_openai_chat_server("200 OK", chat_completion_body());
    let db = Arc::new(Database::memory().expect("memory db"));
    let provider = db
        .add_chinese_provider(config_with_base_url(base_url, "sk-cn-secret"))
        .expect("add chinese provider");
    let binding = db
        .sync_chinese_provider_to_proxy(&provider.id, "codex")
        .expect("sync codex proxy");
    db.set_current_provider("codex", &binding.proxy_provider_id)
        .expect("set current codex provider");

    let server = start_proxy(db.clone()).await;
    let status = server.get_status().await;
    let response = reqwest::Client::new()
        .post(format!(
            "http://{}:{}/v1/chat/completions",
            status.address, status.port
        ))
        .json(&json!({
            "model": "deepseek-chat",
            "stream": false,
            "messages": [{"role": "user", "content": "hello"}]
        }))
        .send()
        .await
        .expect("send codex proxy request");
    let status_code = response.status();
    let response_body = response.text().await.expect("proxy response body");
    server.stop().await.expect("stop proxy");

    assert!(status_code.is_success(), "proxy response: {response_body}");
    assert!(response_body.contains("pong"));

    let request = request_rx
        .recv_timeout(StdDuration::from_secs(2))
        .expect("upstream request captured");
    let upstream_body: Value = serde_json::from_str(&request.body).expect("upstream body json");
    let lower_headers = request.headers.to_ascii_lowercase();

    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/v1/chat/completions");
    assert!(lower_headers.contains("authorization: bearer sk-cn-secret"));
    assert_eq!(upstream_body["model"], "deepseek-chat");
    assert_eq!(upstream_body["messages"][0]["role"], "user");
    assert_chinese_provider_table_excludes_secret(&db, &provider.id, "sk-cn-secret");
}

#[tokio::test]
async fn chinese_provider_proxy_smoke_upstream_errors_redact_api_key() {
    for upstream_status in ["401 Unauthorized", "429 Too Many Requests"] {
        let (base_url, _request_rx) = spawn_openai_chat_server(
            upstream_status,
            r#"{"error":{"message":"bad key sk-cn-secret","type":"auth_error"}}"#,
        );
        let db = Arc::new(Database::memory().expect("memory db"));
        let provider = db
            .add_chinese_provider(config_with_base_url(base_url, "sk-cn-secret"))
            .expect("add chinese provider");
        let binding = db
            .sync_chinese_provider_to_proxy(&provider.id, "codex")
            .expect("sync codex proxy");
        db.set_current_provider("codex", &binding.proxy_provider_id)
            .expect("set current codex provider");

        let server = start_proxy(db).await;
        let status = server.get_status().await;
        let response = reqwest::Client::new()
            .post(format!(
                "http://{}:{}/v1/chat/completions",
                status.address, status.port
            ))
            .json(&json!({
                "model": "deepseek-chat",
                "messages": [{"role": "user", "content": "hello"}]
            }))
            .send()
            .await
            .expect("send codex proxy request");
        let status_code = response.status();
        let response_body = response.text().await.expect("proxy response body");
        server.stop().await.expect("stop proxy");

        assert!(!status_code.is_success());
        assert!(!response_body.contains("sk-cn-secret"));
        assert!(response_body.contains("[redacted]"));
    }
}
