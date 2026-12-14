use crate::models::{BridgeProfilePayload, APP_VERSION};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{oneshot, RwLock};

fn is_allowed_bridge_origin(origin: &str) -> bool {
    if origin.is_empty() || origin.contains('\r') || origin.contains('\n') {
        return false;
    }
    if origin.starts_with("chrome-extension://") || origin.starts_with("moz-extension://") {
        return true;
    }
    for prefix in ["http://127.0.0.1", "http://localhost"] {
        if let Some(rest) = origin.strip_prefix(prefix) {
            if rest.is_empty() || rest.starts_with(':') || rest.starts_with('/') {
                return true;
            }
        }
    }
    false
}

pub struct LocalBridgeServer {
    port: u16,
    shutdown_tx: Option<oneshot::Sender<()>>,
    payload: Arc<RwLock<BridgeProfilePayload>>,
}

impl LocalBridgeServer {
    pub fn new(initial: BridgeProfilePayload) -> Self {
        Self {
            port: 47821,
            shutdown_tx: None,
            payload: Arc::new(RwLock::new(initial)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.shutdown_tx.is_some()
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub async fn update_payload(&self, next: BridgeProfilePayload) {
        let mut guard = self.payload.write().await;
        *guard = next;
    }

    pub async fn start(&mut self, port: u16) -> bool {
        if self.shutdown_tx.is_some() && self.port == port {
            return true;
        }
        self.stop();
        self.port = port;

        let addr = format!("127.0.0.1:{}", port);
        let listener = match TcpListener::bind(&addr).await {
            Ok(l) => l,
            Err(_) => return false,
        };

        let (tx, mut rx) = oneshot::channel::<()>();
        self.shutdown_tx = Some(tx);
        let payload_ref = Arc::clone(&self.payload);

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut rx => {
                        break;
                    }
                    accept_res = listener.accept() => {
                        let Ok((mut stream, _)) = accept_res else { continue };
                        let payload_clone = Arc::clone(&payload_ref);
                        tokio::spawn(async move {
                            let mut buf = [0u8; 2048];
                            let n = match tokio::time::timeout(
                                Duration::from_secs(3),
                                stream.read(&mut buf),
                            )
                            .await
                            {
                                Ok(Ok(n)) if n > 0 => n,
                                _ => return,
                            };
                            let req_str = String::from_utf8_lossy(&buf[..n]);
                            let mut lines = req_str.lines();
                            let first = lines.next().unwrap_or("");
                            let mut parts = first.split_whitespace();
                            let method = parts.next().unwrap_or("");
                            let path = parts.next().unwrap_or("/");

                            let mut origin = String::new();
                            for line in lines {
                                if let Some((k, v)) = line.split_once(':') {
                                    if k.trim().eq_ignore_ascii_case("origin") {
                                        origin = v.trim().to_string();
                                        break;
                                    }
                                }
                            }

                            let cors_header = if is_allowed_bridge_origin(&origin) {
                                format!("Access-Control-Allow-Origin: {}\r\n", origin)
                            } else {
                                String::new()
                            };

                            if method == "OPTIONS" {
                                let resp = format!(
                                    "HTTP/1.1 204 No Content\r\n{}Access-Control-Allow-Methods: GET, OPTIONS\r\nCache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                    cors_header
                                );
                                let _ = tokio::time::timeout(
                                    Duration::from_secs(3),
                                    stream.write_all(resp.as_bytes()),
                                )
                                .await;
                                return;
                            }

                            let (status, body) = if method != "GET" {
                                ("405 Method Not Allowed", r#"{"error":"Method not allowed"}"#.to_string())
                            } else if path == "/api/health" {
                                (
                                    "200 OK",
                                    serde_json::json!({
                                        "status": "ok",
                                        "service": "GeoShield",
                                        "version": APP_VERSION
                                    })
                                    .to_string(),
                                )
                            } else if path == "/api/profile" {
                                let guard = payload_clone.read().await;
                                (
                                    "200 OK",
                                    serde_json::to_string(&*guard).unwrap_or_else(|_| "{}".to_string()),
                                )
                            } else {
                                ("404 Not Found", r#"{"error":"Not found"}"#.to_string())
                            };

                            let resp = format!(
                                "HTTP/1.1 {}\r\n{}Access-Control-Allow-Methods: GET, OPTIONS\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                status,
                                cors_header,
                                body.len(),
                                body
                            );
                            let _ = tokio::time::timeout(
                                Duration::from_secs(3),
                                stream.write_all(resp.as_bytes()),
                            )
                            .await;
                        });
                    }
                }
            }
        });

        true
    }

    pub fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;

    #[test]
    fn cors_origin_validation_blocks_spoofed_localhost_and_crlf() {
        assert!(is_allowed_bridge_origin("chrome-extension://abcdefghijklmnop"));
        assert!(is_allowed_bridge_origin("moz-extension://1234-5678"));
        assert!(is_allowed_bridge_origin("http://127.0.0.1"));
        assert!(is_allowed_bridge_origin("http://127.0.0.1:47821"));
        assert!(is_allowed_bridge_origin("http://localhost:3000"));

        assert!(!is_allowed_bridge_origin(""));
        assert!(!is_allowed_bridge_origin("https://evil.com"));
        assert!(!is_allowed_bridge_origin("http://localhost.evil.com"));
        assert!(!is_allowed_bridge_origin("http://127.0.0.1.evil.com"));
        assert!(!is_allowed_bridge_origin("http://localhost\r\nX-Injected: 1"));
    }

    #[tokio::test]
    async fn local_bridge_serves_health_profile_and_rejects_bad_methods() {
        let probe_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = probe_listener.local_addr().unwrap().port();
        drop(probe_listener);

        let mut server = LocalBridgeServer::new(BridgeProfilePayload::default());
        assert!(server.start(port).await);
        assert!(server.is_running());

        // 1. GET /api/health
        let mut s = TcpStream::connect(format!("127.0.0.1:{}", port)).await.unwrap();
        s.write_all(b"GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: chrome-extension://abc\r\n\r\n")
            .await
            .unwrap();
        let mut resp = String::new();
        s.read_to_string(&mut resp).await.unwrap();
        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.contains("Access-Control-Allow-Origin: chrome-extension://abc"));
        assert!(resp.contains("\"service\":\"GeoShield\""));

        // 2. POST /api/profile -> 405 Method Not Allowed, spoofed origin omitted
        let mut s2 = TcpStream::connect(format!("127.0.0.1:{}", port)).await.unwrap();
        s2.write_all(b"POST /api/profile HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://localhost.evil.com\r\n\r\n")
            .await
            .unwrap();
        let mut resp2 = String::new();
        s2.read_to_string(&mut resp2).await.unwrap();
        assert!(resp2.starts_with("HTTP/1.1 405 Method Not Allowed"));
        assert!(!resp2.contains("Access-Control-Allow-Origin:"));

        // 3. Unknown route -> 404
        let mut s3 = TcpStream::connect(format!("127.0.0.1:{}", port)).await.unwrap();
        s3.write_all(b"GET /nope HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .await
            .unwrap();
        let mut resp3 = String::new();
        s3.read_to_string(&mut resp3).await.unwrap();
        assert!(resp3.starts_with("HTTP/1.1 404 Not Found"));

        server.stop();
        assert!(!server.is_running());
    }
}
