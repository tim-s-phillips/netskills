use crate::oui::lookup_vendor;
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;
use tokio::process::Command;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct NeighborEntry {
    pub ip: String,
    pub mac: String,
    pub state: String,
}

static NEIGHBOR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\S+)\s+dev\s+\S+\s+lladdr\s+([0-9a-fA-F:]+)(?:\s+\S+)*\s+(\S+)\s*$").unwrap()
});

pub fn parse_neighbor_line(line: &str) -> Option<NeighborEntry> {
    let caps = NEIGHBOR_RE.captures(line.trim_end())?;
    Some(NeighborEntry {
        ip: caps[1].to_string(),
        mac: caps[2].to_string(),
        state: caps[3].to_string(),
    })
}

#[derive(Clone, Serialize, Debug)]
pub struct ArpResult {
    pub ip: String,
    pub mac: String,
    pub state: String,
    pub vendor: Option<String>,
}

pub async fn lookup(target: &str) -> Result<ArpResult, String> {
    // Best-effort: a single ping populates the OS neighbor cache. Ignore failures —
    // the target may already be in the cache, or may not respond to ICMP but still
    // have a cached ARP/neighbor entry from other traffic.
    let _ = Command::new("ping").args(["-c", "1", "-W", "1", target]).output().await;

    let output = Command::new("ip")
        .args(["neighbor", "show", target])
        .output()
        .await
        .map_err(|e| format!("failed to run ip neighbor: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let entry = stdout
        .lines()
        .find_map(parse_neighbor_line)
        .ok_or_else(|| format!("no neighbor entry found for {target}"))?;

    let vendor = lookup_vendor(&entry.mac);

    Ok(ArpResult {
        ip: entry.ip,
        mac: entry.mac,
        state: entry.state,
        vendor,
    })
}

#[tauri::command]
pub async fn run_arp(target: String) -> Result<ArpResult, String> {
    lookup(&target).await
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
    fn parses_a_reachable_neighbor_line() {
        let entry =
            parse_neighbor_line("192.168.1.1 dev wlp3s0 lladdr 2a:70:4e:8d:e3:48 REACHABLE")
                .expect("should parse");
        assert_eq!(
            entry,
            NeighborEntry {
                ip: "192.168.1.1".to_string(),
                mac: "2a:70:4e:8d:e3:48".to_string(),
                state: "REACHABLE".to_string(),
            }
        );
    }

    #[test]
    fn parses_the_real_gateway_fixture() {
        let output = fixture("ip_neighbor_gateway.txt");
        let entry = parse_neighbor_line(output.lines().next().unwrap()).expect("should parse");
        assert_eq!(entry.ip, "192.168.1.1");
        assert_eq!(entry.state, "REACHABLE");
    }

    #[test]
    fn parses_a_router_flagged_ipv6_neighbor_line() {
        // Real fixture line has an extra "router" token before the state.
        let entry = parse_neighbor_line(
            "fe80::2870:4eff:fe8d:e348 dev wlp3s0 lladdr 2a:70:4e:8d:e3:48 router REACHABLE",
        )
        .expect("should parse");
        assert_eq!(entry.state, "REACHABLE");
    }
}
