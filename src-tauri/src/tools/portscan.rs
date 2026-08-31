use serde::Serialize;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct PortResult {
    pub port: u16,
    pub open: bool,
}

pub const COMMON_PORTS: &[u16] = &[
    21, 22, 23, 25, 53, 80, 110, 143, 443, 445, 3306, 3389, 5432, 8080, 8443,
];

const CONNECT_TIMEOUT: Duration = Duration::from_millis(800);
const MAX_CONCURRENT: usize = 32;

async fn check_port(target: String, port: u16) -> PortResult {
    let addr = format!("{target}:{port}");
    let open = match addr.parse::<SocketAddr>() {
        Ok(socket_addr) => timeout(CONNECT_TIMEOUT, TcpStream::connect(socket_addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false),
        // Hostname (not a literal IP) — let TcpStream::connect resolve it.
        Err(_) => timeout(CONNECT_TIMEOUT, TcpStream::connect(&addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false),
    };
    PortResult { port, open }
}

pub async fn scan_ports(target: &str, ports: &[u16]) -> Vec<PortResult> {
    use futures_util::stream::{self, StreamExt};

    stream::iter(ports.iter().copied())
        .map(|port| check_port(target.to_string(), port))
        .buffer_unordered(MAX_CONCURRENT)
        .collect()
        .await
}

#[tauri::command]
pub async fn run_portscan(target: String, ports: Option<Vec<u16>>) -> Vec<PortResult> {
    let port_list = ports.unwrap_or_else(|| COMMON_PORTS.to_vec());
    scan_ports(&target, &port_list).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn detects_an_open_port_on_a_real_local_listener() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        // Keep the listener alive for the duration of the scan by accepting in the background.
        tokio::spawn(async move {
            let _ = listener.accept().await;
        });

        let results = scan_ports("127.0.0.1", &[port]).await;

        assert_eq!(results.len(), 1);
        assert!(results[0].open);
        assert_eq!(results[0].port, port);
    }

    #[tokio::test]
    async fn reports_a_closed_port_as_closed() {
        // Bind then immediately drop the listener to free the port, likely leaving it closed
        // for the scan (a small race window exists in theory, but is negligible in practice).
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let results = scan_ports("127.0.0.1", &[port]).await;

        assert_eq!(results.len(), 1);
        assert!(!results[0].open);
    }

    #[tokio::test]
    async fn scans_multiple_ports_concurrently_and_returns_all_results() {
        let results = scan_ports("127.0.0.1", COMMON_PORTS).await;
        assert_eq!(results.len(), COMMON_PORTS.len());
    }
}
