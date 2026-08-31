use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub enum RawEvent {
    Host { hop: u32, ip: String },
    Ping { hop: u32, micros: u64 },
    Cycle { hop: u32 },
}

pub fn parse_raw_line(line: &str) -> Option<RawEvent> {
    let mut parts = line.split_whitespace();
    match parts.next()? {
        "h" => {
            let hop: u32 = parts.next()?.parse().ok()?;
            let ip = parts.next()?.to_string();
            Some(RawEvent::Host { hop, ip })
        }
        "p" => {
            let hop: u32 = parts.next()?.parse().ok()?;
            let micros: u64 = parts.next()?.parse().ok()?;
            Some(RawEvent::Ping { hop, micros })
        }
        "x" => {
            let hop: u32 = parts.next()?.parse().ok()?;
            Some(RawEvent::Cycle { hop })
        }
        _ => None,
    }
}

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct HopStats {
    pub hop: u32,
    pub host: Option<String>,
    pub sent: u32,
    pub received: u32,
    pub loss_pct: f64,
    pub last_ms: Option<f64>,
    pub best_ms: Option<f64>,
    pub worst_ms: Option<f64>,
    pub avg_ms: Option<f64>,
}

#[derive(Default)]
struct HopAccumulator {
    host: Option<String>,
    sent: u32,
    received: u32,
    sum_ms: f64,
    last_ms: Option<f64>,
    best_ms: Option<f64>,
    worst_ms: Option<f64>,
}

/// Folds mtr's raw event stream into per-hop stats. One instance per running
/// MTR panel; call `apply` per parsed line and `snapshot` to get the current
/// table to send to the frontend.
#[derive(Default)]
pub struct MtrAggregator {
    hops: BTreeMap<u32, HopAccumulator>,
}

impl MtrAggregator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, event: RawEvent) {
        match event {
            RawEvent::Host { hop, ip } => {
                self.hops.entry(hop).or_default().host = Some(ip);
            }
            RawEvent::Cycle { hop } => {
                self.hops.entry(hop).or_default().sent += 1;
            }
            RawEvent::Ping { hop, micros } => {
                let ms = micros as f64 / 1000.0;
                let acc = self.hops.entry(hop).or_default();
                acc.received += 1;
                acc.sum_ms += ms;
                acc.last_ms = Some(ms);
                acc.best_ms = Some(acc.best_ms.map_or(ms, |b: f64| b.min(ms)));
                acc.worst_ms = Some(acc.worst_ms.map_or(ms, |w: f64| w.max(ms)));
            }
        }
    }

    pub fn snapshot(&self) -> Vec<HopStats> {
        self.hops
            .iter()
            .map(|(&hop, acc)| {
                let loss_pct = if acc.sent == 0 {
                    0.0
                } else {
                    100.0 * (1.0 - acc.received as f64 / acc.sent as f64)
                };
                HopStats {
                    hop,
                    host: acc.host.clone(),
                    sent: acc.sent,
                    received: acc.received,
                    loss_pct,
                    last_ms: acc.last_ms,
                    best_ms: acc.best_ms,
                    worst_ms: acc.worst_ms,
                    avg_ms: if acc.received > 0 {
                        Some(acc.sum_ms / acc.received as f64)
                    } else {
                        None
                    },
                }
            })
            .collect()
    }
}

use crate::events::emit_line;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

#[tauri::command]
pub async fn run_mtr(
    app: AppHandle,
    panel_id: String,
    target: String,
    registry: tauri::State<'_, crate::binaries::PanelProcessRegistry>,
) -> Result<(), String> {
    let mut child = Command::new("mtr")
        .args(["--raw", "-n", &target])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start mtr: {e}"))?;

    if let Some(pid) = child.id() {
        registry.0.lock().unwrap().insert(panel_id.clone(), pid);
    }

    let stdout = child.stdout.take().ok_or("no stdout handle")?;
    let stderr = child.stderr.take().ok_or("no stderr handle")?;

    // Drain stderr concurrently: mtr's common failure (missing cap_net_raw on
    // mtr-packet) writes to stderr and exits, and reading it only after the stdout
    // loop finishes would risk blocking the child on a full stderr pipe.
    let stderr_task = tokio::spawn(async move {
        let mut buf = String::new();
        let mut reader = BufReader::new(stderr);
        let _ = reader.read_to_string(&mut buf).await;
        buf
    });

    let mut lines = BufReader::new(stdout).lines();
    let mut aggregator = MtrAggregator::new();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(event) = parse_raw_line(&line) {
            aggregator.apply(event);
            emit_line(&app, &panel_id, "update", aggregator.snapshot());
        }
    }

    let status = child.wait().await;
    registry.0.lock().unwrap().remove(&panel_id);
    let status = status.map_err(|e| e.to_string())?;

    if status.success() {
        emit_line(&app, &panel_id, "done", ());
        Ok(())
    } else {
        let stderr_text = stderr_task.await.unwrap_or_default();
        let stderr_text = stderr_text.trim();
        let msg = if stderr_text.is_empty() {
            format!("mtr exited with status {status}")
        } else {
            format!("mtr failed: {stderr_text}")
        };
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
    fn parses_host_line() {
        assert_eq!(
            parse_raw_line("h 0 192.168.1.1"),
            Some(RawEvent::Host {
                hop: 0,
                ip: "192.168.1.1".to_string()
            })
        );
    }

    #[test]
    fn parses_ping_line() {
        assert_eq!(
            parse_raw_line("p 0 2400 33000"),
            Some(RawEvent::Ping { hop: 0, micros: 2400 })
        );
    }

    #[test]
    fn parses_cycle_line() {
        assert_eq!(parse_raw_line("x 0 33000"), Some(RawEvent::Cycle { hop: 0 }));
    }

    #[test]
    fn aggregates_real_fixture_into_hop_stats() {
        let output = fixture("mtr_raw_1.1.1.1.txt");
        let mut agg = MtrAggregator::new();
        for line in output.lines() {
            if let Some(event) = parse_raw_line(line) {
                agg.apply(event);
            }
        }
        let stats = agg.snapshot();

        // Real fixture: 7 hops in the first cycle (indices 0-6), fewer in later cycles.
        assert_eq!(stats.len(), 7);

        let hop0 = &stats[0];
        assert_eq!(hop0.host.as_deref(), Some("192.168.1.1"));
        assert_eq!(hop0.sent, 3); // hop 0 appears in all three cycles
        assert_eq!(hop0.received, 3);
        assert_eq!(hop0.loss_pct, 0.0);

        // Hop 6 only appears (host + ping) in the first cycle, never cycled again
        // (no further "x 6" lines) — sent stays 0 for it since Cycle events drive `sent`.
        let hop6 = stats.iter().find(|h| h.hop == 6).unwrap();
        assert_eq!(hop6.received, 1);
    }

    #[test]
    fn loss_pct_is_zero_when_no_cycles_recorded_yet() {
        let mut agg = MtrAggregator::new();
        agg.apply(RawEvent::Host { hop: 0, ip: "10.0.0.1".to_string() });
        let stats = agg.snapshot();
        assert_eq!(stats[0].loss_pct, 0.0);
    }
}
