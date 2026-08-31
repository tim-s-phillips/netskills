use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub fn event_name(panel_id: &str, suffix: &str) -> String {
    format!("panel:{panel_id}:{suffix}")
}

/// Emits a structured event for one panel's stream, named `panel:{panel_id}:{suffix}`.
/// All streaming tools (ping, traceroute, mtr) push updates through this so the
/// frontend only ever needs to know the panel_id it's listening for.
pub fn emit_line<T: Serialize + Clone>(
    app: &AppHandle,
    panel_id: &str,
    event_suffix: &str,
    payload: T,
) {
    let name = event_name(panel_id, event_suffix);
    if let Err(err) = app.emit(&name, payload) {
        tracing::warn!("failed to emit {name}: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_the_panel_event_name() {
        assert_eq!(event_name("abc-123", "reply"), "panel:abc-123:reply");
    }
}
