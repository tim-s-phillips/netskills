# netskills

A desktop network diagnostics tool bundling ping, traceroute, MTR, DNS
lookup, whois, port scan, and ARP/neighbor lookup behind one dashboard.

## Requirements

- `ping`, `traceroute`, `mtr` system binaries (the app detects and disables
  tool buttons for any that are missing)
- Rust + Cargo, Node.js + npm (for development)

## Development

```bash
npm install
npm run tauri dev
```

## Testing

```bash
npm test                      # frontend (vitest)
cd src-tauri && cargo test    # backend
```

## Design

See `docs/superpowers/specs/2026-08-31-netskills-design.md` for the full
design spec and `docs/superpowers/plans/2026-08-31-netskills-implementation.md`
for the implementation plan this was built from.
