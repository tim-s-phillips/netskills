use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Hop {
    pub hop: u32,
    pub host: String,
    pub time_ms: Option<f64>,
}

static HOP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(\d+)\s+([^\s]+)\s+([\d.]+)\s*ms").unwrap());

static TIMEOUT_HOP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(\d+)\s+\*").unwrap());

pub fn parse_hop_line(line: &str) -> Option<Hop> {
    if let Some(caps) = HOP_RE.captures(line) {
        return Some(Hop {
            hop: caps[1].parse().ok()?,
            host: caps[2].to_string(),
            time_ms: caps[3].parse().ok(),
        });
    }
    if let Some(caps) = TIMEOUT_HOP_RE.captures(line) {
        return Some(Hop {
            hop: caps[1].parse().ok()?,
            host: "*".to_string(),
            time_ms: None,
        });
    }
    None
}

use crate::events::emit_line;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[tauri::command]
pub async fn run_traceroute(
    app: AppHandle,
    panel_id: String,
    target: String,
    registry: tauri::State<'_, crate::binaries::PanelProcessRegistry>,
) -> Result<(), String> {
    // `-q 1` pins traceroute to a single probe per hop. Without it traceroute
    // defaults to 3 probes and prints them all on one line, which `parse_hop_line`
    // (and the captured fixture it is tested against) does not model — a hop whose
    // first probe times out would then be misread as a fully unreachable hop.
    let mut child = Command::new("traceroute")
        .args(["-n", "-q", "1", &target])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start traceroute: {e}"))?;

    if let Some(pid) = child.id() {
        registry.0.lock().unwrap().insert(panel_id.clone(), pid);
    }

    let stdout = child.stdout.take().ok_or("no stdout handle")?;
    let mut lines = BufReader::new(stdout).lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(hop) = parse_hop_line(&line) {
            emit_line(&app, &panel_id, "hop", hop);
        }
    }

    let status = child.wait().await;
    registry.0.lock().unwrap().remove(&panel_id);
    let status = status.map_err(|e| e.to_string())?;
    if status.success() {
        emit_line(&app, &panel_id, "done", ());
        Ok(())
    } else {
        let msg = format!("traceroute exited with status {status}");
        emit_line(&app, &panel_id, "error", msg.clone());
        Err(msg)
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
    fn parses_a_normal_hop_line() {
        let hop = parse_hop_line(" 1  192.168.1.1  1.990 ms").expect("should parse");
        assert_eq!(
            hop,
            Hop {
                hop: 1,
                host: "192.168.1.1".to_string(),
                time_ms: Some(1.990),
            }
        );
    }

    #[test]
    fn parses_all_hops_from_real_fixture() {
        let output = fixture("traceroute_1.1.1.1.txt");
        let hops: Vec<Hop> = output.lines().filter_map(parse_hop_line).collect();
        assert_eq!(hops.len(), 6);
        assert_eq!(hops[0].host, "192.168.1.1");
        assert_eq!(hops[5].host, "1.1.1.1");
    }

    #[test]
    fn parses_a_timeout_hop() {
        let hop = parse_hop_line(" 4  * * *").expect("should parse");
        assert_eq!(hop.host, "*");
        assert_eq!(hop.time_ms, None);
    }

    #[test]
    fn header_line_does_not_parse_as_a_hop() {
        assert_eq!(
            parse_hop_line("traceroute to 1.1.1.1 (1.1.1.1), 30 hops max, 60 byte packets"),
            None
        );
    }
}
