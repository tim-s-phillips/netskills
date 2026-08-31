use std::collections::HashMap;
use std::sync::LazyLock;

const MANUF_DATA: &str = include_str!("../assets/manuf.txt");

/// Three lookup tables, one per prefix length the manuf database actually uses
/// (confirmed by inspecting the real file: only /24, /28, and /36 appear).
/// Longest match wins, so check /36 first, then /28, then /24.
struct OuiTables {
    prefix36: HashMap<String, String>,
    prefix28: HashMap<String, String>,
    prefix24: HashMap<String, String>,
}

fn normalize_mac_hex(mac: &str) -> String {
    mac.chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_uppercase()
}

fn parse_manuf(data: &str) -> OuiTables {
    let mut prefix36 = HashMap::new();
    let mut prefix28 = HashMap::new();
    let mut prefix24 = HashMap::new();

    for line in data.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let mut fields = line.split('\t').map(str::trim);
        let Some(key_field) = fields.next() else { continue };
        // Prefer the long name (3rd column) but fall back to the short name (2nd).
        let short = fields.next().unwrap_or("");
        let long = fields.next().unwrap_or("");
        let vendor = if long.is_empty() { short } else { long };
        if vendor.is_empty() {
            continue;
        }

        if let Some((prefix, bits)) = key_field.split_once('/') {
            let hex = normalize_mac_hex(prefix);
            match bits {
                "36" => {
                    prefix36.insert(hex[..9.min(hex.len())].to_string(), vendor.to_string());
                }
                "28" => {
                    prefix28.insert(hex[..7.min(hex.len())].to_string(), vendor.to_string());
                }
                _ => {}
            }
        } else {
            let hex = normalize_mac_hex(key_field);
            if hex.len() >= 6 {
                prefix24.insert(hex[..6].to_string(), vendor.to_string());
            }
        }
    }

    OuiTables { prefix36, prefix28, prefix24 }
}

static TABLES: LazyLock<OuiTables> = LazyLock::new(|| parse_manuf(MANUF_DATA));

/// Longest-prefix-match vendor lookup for a MAC address, e.g. "58:05:D9:3E:21:DA".
pub fn lookup_vendor(mac: &str) -> Option<String> {
    let hex = normalize_mac_hex(mac);
    if hex.len() < 6 {
        return None;
    }
    if hex.len() >= 9 {
        if let Some(v) = TABLES.prefix36.get(&hex[..9]) {
            return Some(v.clone());
        }
    }
    if hex.len() >= 7 {
        if let Some(v) = TABLES.prefix28.get(&hex[..7]) {
            return Some(v.clone());
        }
    }
    TABLES.prefix24.get(&hex[..6]).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_mac_with_colons_to_uppercase_hex() {
        assert_eq!(normalize_mac_hex("58:05:d9:3e:21:da"), "5805D93E21DA");
    }

    #[test]
    fn looks_up_a_vendor_for_a_real_24_bit_prefix() {
        // 00:00:01 through 00:00:09 are Xerox Corporation per the real bundled file.
        let vendor = lookup_vendor("00:00:05:11:22:33").expect("should find a vendor");
        assert!(vendor.to_lowercase().contains("xerox"), "got: {vendor}");
    }

    #[test]
    fn prefers_the_longer_36_bit_match_over_the_24_bit_one() {
        // 00:1B:C5:00:00/36 -> "Converging Systems Inc." in the real bundled file,
        // which should win over whatever the bare 00:1B:C5 /24 entry (if any) resolves to.
        let vendor = lookup_vendor("00:1B:C5:00:00:05").expect("should find a vendor");
        assert!(
            vendor.to_lowercase().contains("converging"),
            "expected the /36 match to win, got: {vendor}"
        );
    }

    #[test]
    fn returns_none_for_an_unknown_prefix() {
        assert_eq!(lookup_vendor("FF:FF:FF:FF:FF:FF"), None);
    }
}
