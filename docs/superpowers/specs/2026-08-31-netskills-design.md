# netskills — Design Spec

Date: 2026-08-31
Status: Approved for implementation planning

## 1. Purpose

A single desktop application that bundles the network diagnostic tools an
engineer or NOC operator reaches for daily (ping, traceroute, MTR, DNS
lookup, ARP/neighbor lookup, port scan, whois) behind one intuitive,
visually polished interface, so results for a given host can be gathered
and compared without juggling a dozen terminal windows.

## 2. Scope

**In scope (v1):**
- Ping
- Traceroute
- MTR (continuous traceroute, live per-hop loss/latency)
- DNS lookup (A/AAAA/MX/NS/TXT/CNAME)
- Whois
- Port scan / TCP connect check
- ARP / neighbor (MAC + vendor) lookup

**Explicitly deferred (not v1):**
- Subnet calculator
- Full result history/export (persistence, but not full result logs)
- Multi-device/team access (shared NOC dashboard over network)
- Packet capture, SNMP walk, speedtest, TLS/cert checker, GeoIP lookup

**Target user / platform:** a single user (the author), running locally on
this Linux/Hyprland desktop. Not a multi-user or remote-access tool.

**v1 platform is Linux only.** Windows is an explicit future goal (not
v1), noted here so the tool-execution layer is built with that seam in
mind rather than needing a rewrite later — see §3's Portability note.

## 3. Architecture

**Tauri app**: Rust backend + web frontend rendered in the OS webview.
Chosen over a local web server (no team/remote-access need) and over a TUI
(the "beautiful, visually appealing" requirement points to a real GUI).

**Tool execution — hybrid, favoring system tools/libraries that already
solve the hard problems, so netskills never needs root or special
capabilities of its own:**

| Tool | Implementation | Rationale |
|---|---|---|
| Ping | Shell out to system `ping`, parse stdout live, line-by-line | System `ping` already has the right capabilities; stable, well-understood output format |
| Traceroute | Shell out to system `traceroute`, parse per-hop lines | Avoids the app needing raw-socket privileges |
| MTR | Shell out to `mtr --raw` (machine-readable streaming mode) | Already emits structured, easy-to-parse live output |
| DNS lookup | Native Rust DNS resolver library (no subprocess) | Structured records directly, no text parsing |
| Whois | Raw TCP socket to port 43, follow referral chain | Whois is a trivial text protocol; no need for a `whois` binary dependency |
| Port scan / TCP check | Native async TCP connect attempts (`tokio`) | No privileges needed for a connect scan |
| ARP / neighbor lookup | Ping target once (populates OS ARP/neighbor cache) → read `ip neighbor show <ip>` → cross-reference MAC vendor via a small bundled OUI table | Avoids raw-socket/root access; reads what the OS already tracks |

**Missing-tool handling:** if a required system binary (`mtr`,
`traceroute`) isn't installed, the panel that needs it shows a clear
inline error with the Arch package name to install, rather than crashing
or failing silently.

**Portability note (Windows, future):** each row in the table above is
implemented in its own module (`tools::ping`, `tools::traceroute`, etc.),
so a Windows backend later means adding a `#[cfg(target_os = "windows")]`
implementation inside that module rather than restructuring the app. A
shared trait was considered and dropped during implementation planning:
since a build only ever targets one OS at compile time, there's no runtime
dispatch to justify — `cfg`-gated code paths within each tool's existing
module are the idiomatic Rust seam for this, not a trait. Risk varies a lot
by tool:

- **No/low risk — already OS-agnostic:** DNS lookup, Whois, Port scan
  (all native Rust/library code, no shell-out).
- **Moderate risk — different binary/output format on Windows:** Ping
  (`ping.exe` output differs from Linux `ping`), Traceroute (Windows
  `tracert` differs from `traceroute` in flags, default protocol, and
  output), ARP (Windows has no `ip neighbor` — would use `arp -a` or
  `Get-NetNeighbor`).
- **High risk — no standard Windows equivalent:** MTR has no common
  native Windows CLI. Windows support would likely mean replacing the
  shell-out approach with a native cross-platform ICMP library (e.g. a
  Rust ICMP/ping crate) for ping/traceroute/MTR instead of relying on
  system binaries at all — a real design decision to make explicitly
  when Windows support is actually scheduled, not solved here.

This is scoped as an architectural seam to keep open, not work to do now.

## 4. Frontend

**Stack:** Svelte + TypeScript + Tailwind CSS. Chosen for low overhead and
fine-grained reactivity, which fits a dashboard with many independently
live-updating panels better than a heavier framework, and keeps the Tauri
bundle small.

**Interaction model — unified target bar:** one address bar at the top
(IP/hostname, with autocomplete from recent targets). Typing a target once
and launching any tool against it (via a row of tool buttons) is the core
workflow — type once, fire multiple tools at the same target.

**Layout — multi-panel dashboard:** each tool invocation opens as its own
panel in a resizable/tileable workspace, so results for multiple tools
against the same host are visible simultaneously (e.g. Ping + Traceroute +
DNS side by side) — matching NOC at-a-glance diagnosis rather than
switching between tabs one at a time.

**Panel data model:**
```
Panel {
  id: string
  tool: "ping" | "traceroute" | "mtr" | "dns" | "whois" | "portscan" | "arp"
  target: string
  params: ToolParams          // tool-specific (e.g. port range for scan)
  status: "running" | "done" | "error"
  createdAt: timestamp
}
```

Each tool gets its own panel component: a scrolling line list for ping, a
live-refreshing per-hop table for MTR, a hop list for traceroute, a record
table for DNS, a key-value + raw-text view for whois, a port grid for the
scanner, a MAC+vendor card for ARP.

**Streaming:** for live tools (ping, MTR, traceroute), the Rust backend
reads subprocess stdout line-by-line and pushes structured events to the
frontend via Tauri's event bus as they arrive, so panels update in real
time. Closing a panel or hitting Stop kills the underlying subprocess.

## 5. Visual design system

Style: **Technical Dark** (always-dark, no light-mode toggle — the palette
is dark-optimized and this is a single-user tool with no light-mode need).

| Token | Value | Use |
|---|---|---|
| Background | `#0F172A` | App background |
| Card | `#1B2336` | Panel background |
| Border | `#475569` | Panel/divider borders |
| Text | `#F8FAFC` | Primary text |
| Muted text | `#94A3B8` | Secondary/label text |
| Accent (OK) | `#22C55E` | Success states — host up, ping success, port open |
| Destructive | `#EF4444` | Failure states — timeout, host down, port closed |

Typography: **JetBrains Mono** for data/tabular output, **IBM Plex Sans**
for UI chrome (buttons, labels, nav). Minimal glow effects, subtle hover
transitions (150–300ms), no decorative animation that would compete with
dense data readouts.

Accessibility baseline: 4.5:1 text contrast minimum, visible keyboard
focus states, `prefers-reduced-motion` respected, no icon-only controls
without labels.

## 6. Persistence

A lightweight local store (JSON file in Tauri's app data dir — no database
needed at this scale) holding **recent targets and which tools were run
against them**, surfaced as an autocomplete/recent-targets list in the
target bar. Full result history/export is deferred to a later version —
v1 does not persist past panel results, only the target list.

## 7. Testing approach

- **Rust parsers** (ping/traceroute/mtr stdout → structured data): unit
  tests against captured real-output fixtures.
- **DNS/whois/port-scan/ARP**: integration tests against real network
  calls (loopback/well-known hosts), since these are thin wrappers around
  solid libraries/protocols rather than custom parsing logic.
- **Frontend**: light component-level checks for panel rendering logic —
  kept minimal given this is a personal tool, not a shipped product.

## 8. Out of scope / future ideas

### v2 candidates (pain-point-prioritized, 2026-09-01)

Identified from actually using v1. Ordered by expected daily-use impact —
not commitments, each would get its own brainstorm/spec before build:

1. **Result history/log** — closing a panel or quitting the app currently
   loses everything; no way to check "was this host slow 20 minutes ago
   too?" or paste a result into a ticket. A lightweight per-target log
   (last N runs, exportable/copyable) is the highest-priority gap, since
   most of the ideas below build on having history to look back at rather
   than being useful standalone.
2. **Bulk-target / sweep mode** — the unified target bar only ever targets
   one host. Real NOC/lab work is often "check these 10 hosts": paste a
   list or a CIDR range and sweep with ping/ARP for host discovery or mass
   status checks.
3. **Subnet calculator** — pure CIDR math (network/broadcast/usable
   range/host count), no subprocess or privilege complexity at all. Was in
   the original deferred list below; promoted here since it's one of the
   most-reached-for tools for VLSM/lab planning.
4. **Copy/export from any panel** — no way to grab an MTR table or DNS
   record set as text without retyping it. A "copy as text" action per
   panel closes a small but real daily-friction gap.
5. **Persistent workspace** — the dashboard doesn't remember which panels
   were open across restarts (only the recent-targets list persists via
   `history.rs`). Worth it if "the same N tools against the same M hosts"
   turns out to be a recurring session shape.

### Previously deferred, not currently prioritized

Shared/multi-device NOC dashboard mode, packet capture, SNMP walk,
speedtest, TLS/certificate checker, GeoIP lookup. Any of these — and the
v2 candidates above — would be a follow-up spec, not part of this
implementation plan.
