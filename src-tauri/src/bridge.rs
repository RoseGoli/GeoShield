use crate::models::{BridgeProfilePayload, APP_VERSION};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{oneshot, RwLock};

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
                            let n = match stream.read(&mut buf).await {
                                Ok(n) if n > 0 => n,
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

                            let cors_header = if origin.starts_with("chrome-extension://")
                                || origin.starts_with("moz-extension://")
                                || origin.starts_with("http://127.0.0.1")
                                || origin.starts_with("http://localhost")
                            {
                                format!("Access-Control-Allow-Origin: {}\r\n", origin)
                            } else {
                                String::new()
                            };

                            if method == "OPTIONS" {
                                let resp = format!(
                                    "HTTP/1.1 204 No Content\r\n{}Access-Control-Allow-Methods: GET, OPTIONS\r\nCache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                    cors_header
                                );
                                let _ = stream.write_all(resp.as_bytes()).await;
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
                            let _ = stream.write_all(resp.as_bytes()).await;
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
