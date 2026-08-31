use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};

const IANA_WHOIS: &str = "whois.iana.org";
const QUERY_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REFERRAL_HOPS: u8 = 3;

pub async fn query(server: &str, target: &str) -> Result<String, String> {
    let connect = TcpStream::connect((server, 43));
    let mut stream = timeout(QUERY_TIMEOUT, connect)
        .await
        .map_err(|_| format!("connection to {server} timed out"))?
        .map_err(|e| format!("failed to connect to {server}: {e}"))?;

    let request = format!("{target}\r\n");
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|e| format!("failed to send query to {server}: {e}"))?;

    let mut response = String::new();
    timeout(QUERY_TIMEOUT, stream.read_to_string(&mut response))
        .await
        .map_err(|_| format!("read from {server} timed out"))?
        .map_err(|e| format!("failed to read response from {server}: {e}"))?;

    Ok(response)
}

pub async fn whois_lookup(target: &str) -> Result<String, String> {
    let mut server = IANA_WHOIS.to_string();
    let mut last_response = String::new();

    for _ in 0..MAX_REFERRAL_HOPS {
        let response = query(&server, target).await?;
        let next = find_referral(&response);
        last_response = response;
        match next {
            Some(next_server) if next_server != server => server = next_server,
            _ => break,
        }
    }

    Ok(last_response)
}

#[tauri::command]
pub async fn run_whois(target: String) -> Result<String, String> {
    whois_lookup(&target).await
}

pub fn find_referral(response: &str) -> Option<String> {
    for line in response.lines() {
        let lower = line.to_lowercase();
        for prefix in ["refer:", "whois:"] {
            if let Some(rest) = lower.strip_prefix(prefix) {
                let host = rest.trim();
                if !host.is_empty() {
                    return Some(host.to_string());
                }
            }
        }
    }
    None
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
    fn finds_refer_field_in_real_iana_ip_response() {
        let response = fixture("whois_iana_1.1.1.1.txt");
        assert_eq!(find_referral(&response), Some("whois.apnic.net".to_string()));
    }

    #[test]
    fn finds_whois_field_in_real_iana_domain_response() {
        let response = fixture("whois_iana_com.txt");
        assert_eq!(find_referral(&response), Some("whois.verisign-grs.com".to_string()));
    }

    #[test]
    fn returns_none_when_no_referral_field_present() {
        assert_eq!(find_referral("domain: example.com\nstatus: active\n"), None);
    }

    #[tokio::test]
    async fn whois_lookup_follows_referral_to_a_real_registry() {
        let response = whois_lookup("1.1.1.1").await.expect("lookup should succeed");
        // Confirms we actually reached APNIC (the real referral target for 1.1.1.0/24),
        // not just the IANA stub response.
        assert!(
            response.to_lowercase().contains("apnic"),
            "expected APNIC in final response, got: {response}"
        );
    }
}
