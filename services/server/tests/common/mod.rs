//! What the server's integration tests share: the mock LLM, serving a router on a free port, the
//! test client and `hex`. Each test file uses a different subset, hence the allow.
#![allow(dead_code)]

use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

/// `tests/e2e/mock_llm.py` on a free port, killed when dropped. `log` holds the lines it prints, one per request.
pub struct MockLlm {
    child: Child,
    pub port: u16,
    pub log: Arc<Mutex<Vec<String>>>,
}

impl MockLlm {
    pub fn start() -> MockLlm {
        // Port 0: the mock binds a free port itself and names it in its first line, so no other
        // process can take the port between choosing it and binding it.
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/e2e/mock_llm.py");
        let mut child = Command::new("python3").args(["-u", script, "0"]).stdout(Stdio::piped()).spawn().expect("python3 is needed");
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut first = String::new();
        out.read_line(&mut first).unwrap();
        let port = first
            .trim()
            .strip_prefix("mock LLM on http://127.0.0.1:")
            .and_then(|r| r.strip_suffix("/v1"))
            .and_then(|p| p.parse().ok())
            .unwrap_or_else(|| panic!("mock did not start: {first:?}"));
        let log = Arc::new(Mutex::new(Vec::new()));
        let l = log.clone();
        std::thread::spawn(move || {
            for line in out.lines().map_while(Result::ok) {
                l.lock().unwrap().push(line);
            }
        });
        MockLlm { child, port, log }
    }

    /// How many chat requests it has seen.
    pub fn requests(&self) -> usize {
        self.log.lock().unwrap().iter().filter(|l| l.starts_with("POST")).count()
    }
}

impl Drop for MockLlm {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Serves `app` on a free local port in the background, and returns its address.
pub async fn serve(app: axum::Router) -> SocketAddr {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    addr
}

pub fn hex(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// A client that sends the client version header.
pub fn client_builder() -> reqwest::ClientBuilder {
    let mut h = reqwest::header::HeaderMap::new();
    h.insert(tetera_proto::CLIENT_VERSION_HEADER, "0.6.0".parse().unwrap());
    reqwest::Client::builder().default_headers(h)
}

pub fn client() -> reqwest::Client {
    client_builder().build().unwrap()
}
