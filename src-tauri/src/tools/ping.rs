use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct PingReply {
    pub seq: u32,
    pub ttl: Option<u32>,
    pub time_ms: Option<f64>,
}

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct PingSummary {
    pub transmitted: u32,
    pub received: u32,
    pub loss_pct: f64,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
}

static REPLY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"icmp_seq=(\d+)\s+ttl=(\d+)\s+time=([\d.]+)\s*ms").unwrap()
});

static STATS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\d+) packets transmitted, (\d+) received, ([\d.]+)% packet loss").unwrap()
});

static RTT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"rtt min/avg/max/mdev = ([\d.]+)/([\d.]+)/([\d.]+)/[\d.]+ ms").unwrap()
});

pub fn parse_reply_line(line: &str) -> Option<PingReply> {
    let caps = REPLY_RE.captures(line)?;
    Some(PingReply {
        seq: caps[1].parse().ok()?,
        ttl: caps[2].parse().ok(),
        time_ms: caps[3].parse().ok(),
    })
}

pub fn parse_summary(output: &str) -> Option<PingSummary> {
    let stats = STATS_RE.captures(output)?;
    let transmitted: u32 = stats[1].parse().ok()?;
    let received: u32 = stats[2].parse().ok()?;
    let loss_pct: f64 = stats[3].parse().ok()?;

    let (min_ms, avg_ms, max_ms) = match RTT_RE.captures(output) {
        Some(rtt) => (
            rtt[1].parse().ok(),
            rtt[2].parse().ok(),
            rtt[3].parse().ok(),
        ),
        None => (None, None, None),
    };

    Some(PingSummary {
        transmitted,
        received,
        loss_pct,
        min_ms,
        avg_ms,
        max_ms,
    })
}

use crate::events::emit_line;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[tauri::command]
pub async fn run_ping(
    app: AppHandle,
    panel_id: String,
    target: String,
    registry: tauri::State<'_, crate::binaries::PanelProcessRegistry>,
) -> Result<(), String> {
    let mut child = Command::new("ping")
        .arg(&target)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start ping: {e}"))?;

    if let Some(pid) = child.id() {
        registry.0.lock().unwrap().insert(panel_id.clone(), pid);
    }

    let stdout = child.stdout.take().ok_or("no stdout handle")?;
    let mut lines = BufReader::new(stdout).lines();
    let mut full_output = String::new();

    while let Ok(Some(line)) = lines.next_line().await {
        full_output.push_str(&line);
        full_output.push('\n');
        if let Some(reply) = parse_reply_line(&line) {
            emit_line(&app, &panel_id, "reply", reply);
        }
    }

    let _ = child.wait().await;
    registry.0.lock().unwrap().remove(&panel_id);

    match parse_summary(&full_output) {
        Some(summary) => {
            emit_line(&app, &panel_id, "done", summary);
            Ok(())
        }
        None => {
            let msg = "ping produced no parseable summary".to_string();
            emit_line(&app, &panel_id, "error", msg.clone());
            Err(msg)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture(name: &str) -> String {
        let path = format!(
            "{}/../docs/superpowers/fixtures/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read fixture {name}: {e}"))
    }

    #[test]
    fn parses_successful_reply_line() {
        let reply = parse_reply_line("64 bytes from 1.1.1.1: icmp_seq=1 ttl=59 time=5.74 ms")
            .expect("should parse");
        assert_eq!(
            reply,
            PingReply {
                seq: 1,
                ttl: Some(59),
                time_ms: Some(5.74),
            }
        );
    }

    #[test]
    fn parses_all_reply_lines_from_real_fixture() {
        let output = fixture("ping_1.1.1.1.txt");
        let replies: Vec<PingReply> = output.lines().filter_map(parse_reply_line).collect();
        assert_eq!(replies.len(), 4);
        assert_eq!(replies[0].seq, 1);
        assert_eq!(replies[3].seq, 4);
    }

    #[test]
    fn parses_summary_from_successful_fixture() {
        let output = fixture("ping_1.1.1.1.txt");
        let summary = parse_summary(&output).expect("should parse summary");
        assert_eq!(summary.transmitted, 4);
        assert_eq!(summary.received, 4);
        assert_eq!(summary.loss_pct, 0.0);
        assert!(summary.avg_ms.is_some());
    }

    #[test]
    fn parses_summary_from_100_percent_loss_fixture() {
        let output = fixture("ping_timeout_192.0.2.1.txt");
        let summary = parse_summary(&output).expect("should parse summary");
        assert_eq!(summary.transmitted, 3);
        assert_eq!(summary.received, 0);
        assert_eq!(summary.loss_pct, 100.0);
        assert_eq!(summary.min_ms, None);
    }

    #[test]
    fn non_matching_line_returns_none() {
        assert_eq!(parse_reply_line("PING 1.1.1.1 (1.1.1.1) 56(84) bytes of data."), None);
    }
}
