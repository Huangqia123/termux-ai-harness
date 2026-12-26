use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::http;

const MAX_BODY: usize = 128 * 1024;
const MAX_ACCEPT_BODY: usize = 1024 * 1024;

#[derive(Clone)]
struct Gateway {
    token: String,
    upstream: String,
    max_tokens: u64,
    default_model: String,
}

struct Request {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{}", crate::version_string("taih-gateway"));
        return 0;
    }

    let mut port: u16 = 8766;
    let mut rotate = false;
    let mut upstream = "http://127.0.0.1:11434".to_string();
    let mut max_tokens: u64 = 800;
    let mut default_model = "qwen2.5:1.5b".to_string();
    let mut token_file: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse::<u16>().ok()) {
                    Some(v) => port = v,
                    None => {
                        eprintln!("error: --port requires a valid port");
                        return 2;
                    }
                }
            }
            "--rotate" => rotate = true,
            "--upstream" => {
                i += 1;
                match args.get(i) {
                    Some(v) => upstream = v.clone(),
                    None => {
                        eprintln!("error: --upstream requires a URL");
                        return 2;
                    }
                }
            }
            "--max-tokens" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|v| v.parse::<u64>().ok()) {
                    max_tokens = v;
                }
            }
            "--default-model" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    default_model = v.clone();
                }
            }
            "--token-file" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    token_file = Some(PathBuf::from(v));
                }
            }
            _ => {}
        }
        i += 1;
    }

    let token_path = token_file.unwrap_or_else(|| PathBuf::from("gateway_token.txt"));
    let token = match load_token(&token_path, rotate) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error loading token: {}", e);
            return 1;
        }
    };

    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("bind 127.0.0.1:{} failed: {}", port, e);
            return 1;
        }
    };
    let gw = Arc::new(Gateway {
        token: token.clone(),
        upstream,
        max_tokens,
        default_model,
    });
    println!("网关已启动  http://127.0.0.1:{}", port);
    println!("令牌        {}", token);
    let _ = io::stdout().flush();

    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                let g = gw.clone();
                thread::spawn(move || {
                    if let Err(e) = g.handle(stream) {
                        eprintln!("request error: {}", e);
                    }
                });
            }
            Err(e) => eprintln!("accept error: {}", e),
        }
    }
    0
}

impl Gateway {
    fn authorized(&self, req: &Request) -> bool {
        let candidate = req
            .header("x-exam-token")
            .map(|s| s.to_string())
            .or_else(|| {
                req.header("authorization").and_then(|a| {
                    if a.len() >= 7 && a[..7].eq_ignore_ascii_case("bearer ") {
                        Some(a[7..].trim().to_string())
                    } else {
                        None
                    }
                })
            })
            .or_else(|| query_param(&req.query, "token"))
            .unwrap_or_default();
        constant_time_eq(candidate.as_bytes(), self.token.as_bytes())
    }

    fn handle(&self, mut stream: TcpStream) -> Result<(), String> {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(300)));
        let read_stream = stream.try_clone().map_err(|e| format!("clone stream: {}", e))?;
        let mut reader = BufReader::new(read_stream);
        let req = match read_request(&mut reader)? {
            Some(r) => r,
            None => return Ok(()),
        };

        if req.method == "OPTIONS" {
            return write_empty(&mut stream, 204);
        }

        if req.method == "GET" {
            return match req.path.as_str() {
                "/" | "/health" => {
                    if !self.authorized(&req) {
                        return write_json(&mut stream, 401, &json!({"error": "bad token"}));
                    }
                    let body = self.health_body();
                    write_json(&mut stream, 200, &body)
                }
                "/v1/models" => {
                    if !self.authorized(&req) {
                        return write_json(&mut stream, 401, &json!({"error": "bad token"}));
                    }
                    write_json(
                        &mut stream,
                        200,
                        &json!({
                            "object": "list",
                            "data": [{"id": self.default_model, "object": "model"}]
                        }),
                    )
                }
                _ => write_json(&mut stream, 404, &json!({"error": "not found"})),
            };
        }

        if req.method != "POST" {
            return write_json(&mut stream, 404, &json!({"error": "not found"}));
        }
        if req.path != "/v1/chat/completions" && req.path != "/v1/completions" {
            return write_json(&mut stream, 404, &json!({"error": "not found"}));
        }
        if !self.authorized(&req) {
            return write_json(&mut stream, 401, &json!({"error": "bad token"}));
        }
        if req.body.is_empty() || req.body.len() > MAX_BODY {
            return write_json(&mut stream, 413, &json!({"error": "body too large or empty"}));
        }
        let mut body: Value = match serde_json::from_slice(&req.body) {
            Ok(v) => v,
            Err(_) => return write_json(&mut stream, 400, &json!({"error": "invalid json"})),
        };
        let obj = match body.as_object_mut() {
            Some(o) => o,
            None => return write_json(&mut stream, 400, &json!({"error": "invalid json"})),
        };
        obj.entry("model")
            .or_insert_with(|| Value::String(self.default_model.clone()));
        if let Some(mt) = obj.get("max_tokens").and_then(|v| v.as_u64()) {
            obj.insert("max_tokens".to_string(), json!(mt.min(self.max_tokens)));
        }
        let stream_requested = obj.get("stream").and_then(|v| v.as_bool()).unwrap_or(false);
        let body_bytes = serde_json::to_vec(&body).map_err(|e| format!("encode body: {}", e))?;

        let upstream_url = format!(
            "{}{}",
            self.upstream.trim_end_matches('/'),
            if req.path.is_empty() { "/" } else { &req.path }
        );
        let headers = [("Content-Type", "application/json")];

        if !stream_requested {
            let resp = match http::request(
                "POST",
                &upstream_url,
                &headers,
                Some(&body_bytes),
                Duration::from_secs(300),
            ) {
                Ok(r) => r,
                Err(e) => {
                    return write_json(&mut stream, 502, &json!({"error": format!("upstream: {}", e)}));
                }
            };
            let ct = resp
                .header("content-type")
                .unwrap_or("application/json; charset=utf-8")
                .to_string();
            return write_raw(&mut stream, resp.status, &ct, &resp.body);
        }

        let mut upstream = match http::request_stream(
            "POST",
            &upstream_url,
            &headers,
            Some(&body_bytes),
            Duration::from_secs(300),
        ) {
            Ok(s) => s,
            Err(e) => {
                return write_json(&mut stream, 502, &json!({"error": format!("upstream: {}", e)}));
            }
        };
        if upstream.status < 200 || upstream.status >= 300 {
            let err_body = upstream.read_to_end().unwrap_or_default();
            let msg = String::from_utf8_lossy(&err_body).chars().take(500).collect::<String>();
            return write_json(&mut stream, upstream.status, &json!({"error": msg}));
        }

        let head = "HTTP/1.1 200 OK\r\n\
Content-Type: text/event-stream; charset=utf-8\r\n\
Cache-Control: no-cache\r\n\
X-Accel-Buffering: no\r\n\
Transfer-Encoding: chunked\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Headers: Content-Type, X-Exam-Token, Authorization\r\n\
Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
Access-Control-Max-Age: 86400\r\n\
Connection: close\r\n\r\n";
        stream
            .write_all(head.as_bytes())
            .map_err(|e| format!("write SSE headers: {}", e))?;
        loop {
            match upstream.read_chunk() {
                Ok(Some(chunk)) => {
                    if stream
                        .write_all(format!("{:X}\r\n", chunk.len()).as_bytes())
                        .and_then(|_| stream.write_all(&chunk))
                        .and_then(|_| stream.write_all(b"\r\n"))
                        .and_then(|_| stream.flush())
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    eprintln!("stream relay error: {}", e);
                    break;
                }
            }
        }
        let _ = stream.write_all(b"0\r\n\r\n");
        let _ = stream.flush();
        Ok(())
    }

    fn health_body(&self) -> Value {
        let url = format!("{}/api/tags", self.upstream.trim_end_matches('/'));
        let models: Vec<String> = match http::get(&url, Duration::from_secs(5)) {
            Ok(resp) if resp.status >= 200 && resp.status < 300 => {
                match serde_json::from_slice::<Value>(&resp.body) {
                    Ok(v) => v
                        .get("models")
                        .and_then(|m| m.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|m| m.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    Err(e) => vec![format!("(ollama 响应无效: {})", e)],
                }
            }
            Ok(resp) => vec![format!("(ollama 未就绪: HTTP {})", resp.status)],
            Err(e) => vec![format!("(ollama 未就绪: {})", e)],
        };
        json!({"ok": true, "models": models, "engine": "ollama"})
    }
}

fn read_request(reader: &mut BufReader<TcpStream>) -> Result<Option<Request>, String> {
    let mut first = String::new();
    let n = reader
        .read_line(&mut first)
        .map_err(|e| format!("read request line: {}", e))?;
    if n == 0 {
        return Ok(None);
    }
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("missing method")?.to_string();
    let target = parts.next().ok_or("missing path")?.to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("read header: {}", e))?;
        if n == 0 {
            break;
        }
        let trim = line.trim_end_matches(['\r', '\n']);
        if trim.is_empty() {
            break;
        }
        if let Some((k, v)) = trim.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let content_length: usize = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0);
    if content_length > MAX_ACCEPT_BODY {
        return Err("request body too large".to_string());
    }
    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader
            .read_exact(&mut body)
            .map_err(|e| format!("read request body: {}", e))?;
    }
    Ok(Some(Request {
        method,
        path,
        query,
        headers,
        body,
    }))
}

fn write_empty(stream: &mut TcpStream, status: u16) -> Result<(), String> {
    let head = format!(
        "HTTP/1.1 {} {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, X-Exam-Token, Authorization\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Max-Age: 86400\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        status,
        reason(status)
    );
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.flush())
        .map_err(|e| format!("write response: {}", e))
}

fn write_raw(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8]) -> Result<(), String> {
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, X-Exam-Token, Authorization\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Max-Age: 86400\r\nConnection: close\r\n\r\n",
        status,
        reason(status),
        content_type,
        body.len()
    );
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.write_all(body))
        .and_then(|_| stream.flush())
        .map_err(|e| format!("write response: {}", e))
}

fn write_json(stream: &mut TcpStream, status: u16, value: &Value) -> Result<(), String> {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{\"error\":\"encode\"}".to_vec());
    write_raw(stream, status, "application/json; charset=utf-8", &body)
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        413 => "Payload Too Large",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Response",
    }
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(k) == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn load_token(path: &PathBuf, rotate: bool) -> Result<String, String> {
    if !rotate {
        if let Ok(s) = fs::read_to_string(path) {
            let t = s.trim();
            if !t.is_empty() {
                return Ok(t.to_string());
            }
        }
    }
    let token = random_token();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("open token file: {}", e))?;
    f.write_all(token.as_bytes()).map_err(|e| format!("write token: {}", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(token)
}

fn random_token() -> String {
    let mut bytes = [0u8; 18];
    let ok = File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut bytes))
        .is_ok();
    if !ok {
        let mut x = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678_9abc_def0);
        for b in bytes.iter_mut() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = (x & 0xff) as u8;
        }
    }
    base64_url(&bytes)
}

fn base64_url(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | data[i + 2] as u32;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    match data.len() - i {
        1 => {
            let n = (data[i] as u32) << 16;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
        }
        2 => {
            let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8);
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_matches_known() {
        assert_eq!(base64_url(b"hello"), "aGVsbG8");
        assert_eq!(base64_url(b"abc"), "YWJj");
    }

    #[test]
    fn token_is_urlsafe_and_long() {
        let t = random_token();
        assert!(t.len() >= 20);
        assert!(t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    }

    #[test]
    fn query_decode() {
        assert_eq!(query_param("a=1&token=ab%2Bcd", "token").as_deref(), Some("ab+cd"));
    }

    #[test]
    fn constant_time_compare() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
    }
}