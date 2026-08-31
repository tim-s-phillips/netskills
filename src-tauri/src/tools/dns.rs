use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::{RData, RecordType};
use serde::Serialize;

#[derive(Clone, Serialize, Debug)]
pub struct DnsRecord {
    pub record_type: String,
    pub value: String,
}

pub async fn lookup_all(target: &str) -> Result<Vec<DnsRecord>, String> {
    let resolver = TokioResolver::builder_tokio()
        .map_err(|e| format!("failed to read system DNS config: {e}"))?
        .build()
        .map_err(|e| format!("failed to build DNS resolver: {e}"))?;

    let mut records = Vec::new();
    let fqdn = if target.ends_with('.') {
        target.to_string()
    } else {
        format!("{target}.")
    };

    if let Ok(response) = resolver.lookup_ip(fqdn.as_str()).await {
        for ip in response.iter() {
            records.push(DnsRecord {
                record_type: if ip.is_ipv4() { "A".into() } else { "AAAA".into() },
                value: ip.to_string(),
            });
        }
    }

    // In hickory-resolver 0.26.1, `mx_lookup`/`ns_lookup`/`txt_lookup` and the generic
    // `lookup()` all return the same untyped `Lookup` struct (unlike `lookup_ip`, which
    // returns a typed `LookupIp` with its own `.iter()`). `Lookup` doesn't have `.iter()`;
    // instead we go through `.answers()` (`&[Record]`) and pull typed `RData` out of each
    // record's public `data` field.
    if let Ok(response) = resolver.mx_lookup(fqdn.as_str()).await {
        for record in response.answers() {
            if let RData::MX(mx) = &record.data {
                records.push(DnsRecord {
                    record_type: "MX".into(),
                    value: mx.to_string(),
                });
            }
        }
    }

    if let Ok(response) = resolver.ns_lookup(fqdn.as_str()).await {
        for record in response.answers() {
            if let RData::NS(ns) = &record.data {
                records.push(DnsRecord {
                    record_type: "NS".into(),
                    value: ns.to_string(),
                });
            }
        }
    }

    if let Ok(response) = resolver.txt_lookup(fqdn.as_str()).await {
        for record in response.answers() {
            if let RData::TXT(txt) = &record.data {
                records.push(DnsRecord {
                    record_type: "TXT".into(),
                    value: txt.to_string(),
                });
            }
        }
    }

    if let Ok(response) = resolver.lookup(fqdn.as_str(), RecordType::CNAME).await {
        for record in response.answers() {
            if let RData::CNAME(name) = &record.data {
                records.push(DnsRecord {
                    record_type: "CNAME".into(),
                    value: name.to_string(),
                });
            }
        }
    }

    if records.is_empty() {
        return Err(format!("no DNS records found for {target}"));
    }

    Ok(records)
}

#[tauri::command]
pub async fn run_dns(target: String) -> Result<Vec<DnsRecord>, String> {
    lookup_all(&target).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn looks_up_a_records_for_a_known_domain() {
        let records = lookup_all("cloudflare.com").await.expect("lookup should succeed");
        assert!(
            records.iter().any(|r| r.record_type == "A" || r.record_type == "AAAA"),
            "expected at least one A or AAAA record, got {records:?}"
        );
    }

    #[tokio::test]
    async fn returns_an_error_for_a_domain_with_no_records() {
        // A syntactically valid but certainly-unregistered domain.
        let result = lookup_all("this-domain-should-not-exist-netskills-test.invalid").await;
        assert!(result.is_err());
    }
}
