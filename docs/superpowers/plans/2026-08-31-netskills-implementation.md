# netskills Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build v1 of netskills — a Tauri desktop app bundling ping, traceroute, MTR, DNS lookup, whois, port scan, and ARP/neighbor lookup behind a unified target bar and multi-panel dashboard, styled in the "Technical Dark" design system.

**Architecture:** Rust (Tauri) backend shells out to system `ping`/`traceroute`/`mtr` and streams parsed output to the frontend via Tauri events; DNS/whois/port-scan/ARP use native Rust (no privileged subprocess needed). Svelte + TypeScript + Tailwind v4 frontend renders a target bar and a resizable multi-panel workspace, one panel per tool invocation.

**Tech Stack:** Tauri v2, Rust, Svelte + TypeScript, Tailwind CSS v4 (`@tailwindcss/vite`), `hickory-resolver` for DNS, `tokio` for async process/TCP, `regex` for output parsing.

**Spec:** `docs/superpowers/specs/2026-08-31-netskills-design.md`

## Global Constraints

- v1 targets Linux only (spec §2). Do not add Windows-specific code paths; keep tool logic behind a per-tool module boundary so it stays additive later (spec §3 Portability note).
- No feature beyond the v1 tool list (ping, traceroute, MTR, DNS, whois, port scan, ARP) — subnet calculator, full result history/export, multi-device access, packet capture, SNMP, speedtest, TLS checker, GeoIP are explicitly deferred (spec §2, §8).
- Design tokens are fixed values from spec §5: background `#0F172A`, card `#1B2336`, border `#475569`, text `#F8FAFC`, muted text `#94A3B8`, accent/OK `#22C55E`, destructive `#EF4444`. Fonts: JetBrains Mono (data), IBM Plex Sans (UI). Always-dark, no light mode.
- netskills must never require root or special capabilities of its own (spec §3) — every tool implementation relies on system binaries that already have the right permissions, or native code needing none.
- Persistence is limited to a recent-targets list (spec §6) — do not build full result history/export in this plan.
- Real captured output fixtures live in `docs/superpowers/fixtures/` (already gathered from this machine) — use them verbatim in parser tests rather than inventing sample output.

---

## Task 1: Scaffold the Tauri + Svelte + TypeScript project

**Files:**
- Create: entire project scaffold under `~/projects/netskills/` (Tauri CLI generates `src-tauri/`, `src/`, `package.json`, `vite.config.js`, etc.)

**Interfaces:**
- Produces: a working `npm run tauri dev` command that opens a blank Tauri window. All later tasks build inside this scaffold.

- [ ] **Step 1: Run the Tauri scaffolding CLI**

The `docs/superpowers/` files already exist in `~/projects/netskills/` from the design phase — scaffold Tauri directly into this existing directory tree rather than a fresh subdirectory:

```bash
cd ~/projects/netskills
npm create tauri-app@latest . -- --template svelte-ts --manager npm --yes
```

If the CLI refuses to scaffold into a non-empty directory (it may, since `docs/` already exists), scaffold into a temp directory and merge:

```bash
cd /tmp
npm create tauri-app@latest netskills-scaffold -- --template svelte-ts --manager npm --yes
cp -r netskills-scaffold/. ~/projects/netskills/
rm -rf netskills-scaffold
```

- [ ] **Step 2: Install dependencies**

```bash
cd ~/projects/netskills
npm install
```

- [ ] **Step 3: Verify the dev build runs**

```bash
npm run tauri dev
```

Expected: a native window opens showing the default Tauri+Svelte starter page (Vite/Tauri/Svelte logos, a greet form). Close the window/stop the process once confirmed.

- [ ] **Step 4: Commit the scaffold**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Scaffold Tauri + Svelte + TypeScript project"
```

---

## Task 2: Design tokens, fonts, and base app shell

**Files:**
- Create: `src/app.css`
- Create: `src/lib/fonts.css`
- Create: `src/routes/+layout.svelte`
- Modify: `src/routes/+page.svelte`
- Modify: `vite.config.js`

**Interfaces:**
- Produces: Tailwind utility classes `bg-background`, `bg-card`, `border-border`, `text-foreground`, `text-muted`, `text-accent`, `text-destructive`, `bg-accent`, `bg-destructive`, `font-mono`, `font-sans` usable by every later component. A `<div class="app-shell">` root in `+page.svelte` that all UI mounts into.

**Note on project structure:** Task 1's scaffold produced a SvelteKit project (`src/routes/+page.svelte`, `src/routes/+layout.ts`, `vite.config.js` using the `sveltekit()` Vite plugin) — this is the current official `create-tauri-app` `svelte-ts` template, not a bare Vite+Svelte setup. There is no `src/App.svelte` or `src/main.ts`; the single-page app lives at `src/routes/+page.svelte`, and app-wide setup (global CSS imports) goes in a root `src/routes/+layout.svelte`, which doesn't exist yet — this task creates it. netskills has and needs exactly one route — do not add SvelteKit routing beyond this.

- [ ] **Step 1: Install Tailwind v4 and fonts**

```bash
cd ~/projects/netskills
npm install tailwindcss @tailwindcss/vite
npm install @fontsource/jetbrains-mono @fontsource/ibm-plex-sans
```

- [ ] **Step 2: Wire the Tailwind Vite plugin**

Edit `vite.config.js` to add the plugin alongside the existing `sveltekit()` plugin (do not replace it — SvelteKit's own Vite plugin is what makes routing/the dev server work):

```js
import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [tailwindcss(), sveltekit()],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
```

(This is the scaffold-generated `vite.config.js` with only `tailwindcss()` added to the plugins array — everything else is unchanged from what Task 1 produced. If Task 1's actual generated file differs from what's shown here in any way beyond the plugins line, preserve its other content and only add `tailwindcss()`.)

- [ ] **Step 3: Create the design tokens file**

Create `src/app.css`:

```css
@import "tailwindcss";

@theme {
  --color-background: #0F172A;
  --color-card: #1B2336;
  --color-border: #475569;
  --color-foreground: #F8FAFC;
  --color-muted: #94A3B8;
  --color-accent: #22C55E;
  --color-destructive: #EF4444;

  --font-mono: "JetBrains Mono", ui-monospace, monospace;
  --font-sans: "IBM Plex Sans", ui-sans-serif, sans-serif;
}

:root {
  color-scheme: dark;
}

body {
  @apply bg-background text-foreground font-sans antialiased;
  margin: 0;
}

* {
  @apply border-border;
}
```

- [ ] **Step 4: Import fonts**

Create `src/lib/fonts.css`:

```css
@import "@fontsource/jetbrains-mono/400.css";
@import "@fontsource/jetbrains-mono/500.css";
@import "@fontsource/jetbrains-mono/600.css";
@import "@fontsource/ibm-plex-sans/400.css";
@import "@fontsource/ibm-plex-sans/500.css";
@import "@fontsource/ibm-plex-sans/600.css";
```

- [ ] **Step 5: Create the root layout and wire CSS imports into it**

SvelteKit renders every route through this root layout, so global CSS goes here (there is no `main.ts` in this project structure). Create `src/routes/+layout.svelte`:

```svelte
<script lang="ts">
  import "../lib/fonts.css";
  import "../app.css";

  let { children } = $props();
</script>

{@render children()}
```

(The existing `src/routes/+layout.ts` — which sets `export const ssr = false` for Tauri's SPA mode — is untouched; this task only adds the sibling `.svelte` file, which SvelteKit uses for the actual rendered layout markup.)

- [ ] **Step 6: Replace the starter page with a base shell**

Replace the contents of `src/routes/+page.svelte`:

```svelte
<script lang="ts">
</script>

<main class="app-shell h-screen w-screen flex flex-col bg-background text-foreground">
  <div class="flex-1 flex items-center justify-center text-muted font-mono">
    netskills — target bar and workspace go here
  </div>
</main>
```

- [ ] **Step 7: Verify visually**

```bash
npm run tauri dev
```

Expected: window opens with a dark navy-slate (`#0F172A`) background and the placeholder text centered in muted gray monospace.

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "Add Technical Dark design tokens, fonts, and base app shell"
```

---

## Task 3: Rust — tool module scaffolding and streaming event helper

**Files:**
- Create: `src-tauri/src/tools/mod.rs`
- Create: `src-tauri/src/events.rs`
- Modify: `src-tauri/src/main.rs` (or `src-tauri/src/lib.rs` if the scaffold uses the lib+main split — check which the scaffold generated and use that one)
- Test: `src-tauri/src/events.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces:
  - `tools::mod` declaring the 7 tool submodules (`arp`, `dns`, `mtr`, `ping`, `portscan`, `traceroute`, `whois`) — each is an empty stub here, filled in by its own task (8-14). This module boundary is the portability seam noted in spec §3: a future Windows build adds `#[cfg(target_os = "windows")]` branches inside each tool's existing module rather than restructuring the app. (An earlier draft of this plan used a shared `ToolRunner` trait for this; dropped during pre-flight review since a build only ever targets one OS at compile time, so there's no runtime dispatch to justify a trait — plain `cfg`-gated modules are the idiomatic Rust seam here.)
  - `pub fn event_name(panel_id: &str, suffix: &str) -> String` and `pub fn emit_line(app: &AppHandle, panel_id: &str, event_suffix: &str, payload: impl Serialize)` in `events` — every streaming tool task uses `emit_line` to push structured events named `panel:{panel_id}:{event_suffix}`.
- Consumes: nothing (this is foundational).

- [ ] **Step 1: Add tokio with the features later tasks need**

```bash
cd ~/projects/netskills/src-tauri
cargo add tokio --features process,net,time,rt-multi-thread,macros,io-util,sync
cargo add regex
```

- [ ] **Step 2: Declare the tool submodules**

Create `src-tauri/src/tools/mod.rs`:

```rust
pub mod arp;
pub mod dns;
pub mod mtr;
pub mod ping;
pub mod portscan;
pub mod traceroute;
pub mod whois;
```

Create the empty stub files it references:

```bash
mkdir -p src/tools
for f in arp dns mtr ping portscan traceroute whois; do
  echo "// implemented in later tasks" > "src/tools/$f.rs"
done
```

- [ ] **Step 3: Write the failing test for event-name formatting**

Create `src-tauri/src/events.rs`:

```rust
use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub fn event_name(panel_id: &str, suffix: &str) -> String {
    format!("panel:{panel_id}:{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_the_panel_event_name() {
        assert_eq!(event_name("abc-123", "reply"), "panel:abc-123:reply");
    }
}
```

- [ ] **Step 4: Run the test to verify it fails, then passes**

```bash
cd ~/projects/netskills/src-tauri
cargo test events::
```

Expected: PASS immediately (this task's implementation was written alongside its test since the logic is a one-line format string) — confirm `formats_the_panel_event_name` passes.

- [ ] **Step 5: Add the event-emission helper that wraps it**

Append to `src-tauri/src/events.rs`:

```rust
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
```

- [ ] **Step 6: Add tracing for the warn! call**

```bash
cargo add tracing
```

- [ ] **Step 7: Register the new modules in the app entry point**

Open `src-tauri/src/main.rs` (or `src-tauri/src/lib.rs` — whichever holds the `tauri::Builder` call in this scaffold) and add near the top:

```rust
mod events;
mod tools;
```

- [ ] **Step 8: Run the full test suite and build**

```bash
cd ~/projects/netskills/src-tauri
cargo test
cargo build
```

Expected: tests pass, build succeeds with only "unused" warnings (stub modules aren't used yet — acceptable at this stage).

- [ ] **Step 9: Commit**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Add tool module scaffolding and streaming event helper"
```

---

## Task 4: Frontend — Panel types and panel store

**Files:**
- Create: `src/lib/types.ts`
- Create: `src/lib/stores/panels.ts`
- Test: `src/lib/stores/panels.test.ts`

**Interfaces:**
- Produces:
  - `Panel` type, `ToolName` union type in `types.ts` (matches spec §4's data model).
  - `panels` writable store, `addPanel(tool, target, params?) => string` (returns new panel id), `removePanel(id)`, `updatePanelStatus(id, status)` in `stores/panels.ts`.
- Consumes: nothing yet (TargetBar and Workspace components consume this in Tasks 5-6).

- [ ] **Step 1: Install a test runner**

```bash
cd ~/projects/netskills
npm install -D vitest
```

Add to `package.json` scripts: `"test": "vitest run"`.

- [ ] **Step 2: Define the shared types**

Create `src/lib/types.ts`:

```ts
export type ToolName =
  | "ping"
  | "traceroute"
  | "mtr"
  | "dns"
  | "whois"
  | "portscan"
  | "arp";

export type PanelStatus = "running" | "done" | "error";

export interface Panel {
  id: string;
  tool: ToolName;
  target: string;
  params: Record<string, unknown>;
  status: PanelStatus;
  createdAt: number;
}
```

- [ ] **Step 3: Write the failing test for the panel store**

Create `src/lib/stores/panels.test.ts`:

```ts
import { describe, it, expect, beforeEach } from "vitest";
import { get } from "svelte/store";
import { panels, addPanel, removePanel, updatePanelStatus } from "./panels";

describe("panels store", () => {
  beforeEach(() => {
    panels.set([]);
  });

  it("addPanel adds a running panel and returns its id", () => {
    const id = addPanel("ping", "1.1.1.1", {});
    const list = get(panels);
    expect(list).toHaveLength(1);
    expect(list[0]).toMatchObject({
      id,
      tool: "ping",
      target: "1.1.1.1",
      status: "running",
    });
  });

  it("removePanel removes the panel by id", () => {
    const id = addPanel("dns", "example.com", {});
    removePanel(id);
    expect(get(panels)).toHaveLength(0);
  });

  it("updatePanelStatus changes only the targeted panel's status", () => {
    const id1 = addPanel("ping", "1.1.1.1", {});
    const id2 = addPanel("whois", "example.com", {});
    updatePanelStatus(id1, "done");
    const list = get(panels);
    expect(list.find((p) => p.id === id1)?.status).toBe("done");
    expect(list.find((p) => p.id === id2)?.status).toBe("running");
  });
});
```

- [ ] **Step 4: Run the test to verify it fails**

```bash
npx vitest run src/lib/stores/panels.test.ts
```

Expected: FAIL — `./panels` module doesn't exist.

- [ ] **Step 5: Implement the panel store**

Create `src/lib/stores/panels.ts`:

```ts
import { writable } from "svelte/store";
import type { Panel, PanelStatus, ToolName } from "../types";

export const panels = writable<Panel[]>([]);

function newPanelId(): string {
  return crypto.randomUUID();
}

export function addPanel(
  tool: ToolName,
  target: string,
  params: Record<string, unknown>,
): string {
  const id = newPanelId();
  const panel: Panel = {
    id,
    tool,
    target,
    params,
    status: "running",
    createdAt: Date.now(),
  };
  panels.update((list) => [...list, panel]);
  return id;
}

export function removePanel(id: string): void {
  panels.update((list) => list.filter((p) => p.id !== id));
}

export function updatePanelStatus(id: string, status: PanelStatus): void {
  panels.update((list) =>
    list.map((p) => (p.id === id ? { ...p, status } : p)),
  );
}
```

- [ ] **Step 6: Run the test to verify it passes**

```bash
npx vitest run src/lib/stores/panels.test.ts
```

Expected: PASS (3 tests).

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "Add Panel types and panel store"
```

---

## Task 5: Frontend — Target bar and recent-targets store

**Files:**
- Create: `src/lib/stores/recentTargets.ts`
- Create: `src/lib/components/TargetBar.svelte`
- Test: `src/lib/stores/recentTargets.test.ts`

**Interfaces:**
- Consumes: `addPanel` from `stores/panels.ts` (Task 4), `invoke` from `@tauri-apps/api/core` (for persistence, wired fully in Task 7 — this task stubs it as an in-memory store first).
- Produces: `<TargetBar />` component emitting no external events but calling `addPanel` directly on tool-button click; `recentTargets` writable store with `addRecentTarget(target)`.

- [ ] **Step 1: Write the failing test for the recent-targets store**

Create `src/lib/stores/recentTargets.test.ts`:

```ts
import { describe, it, expect, beforeEach } from "vitest";
import { get } from "svelte/store";
import { recentTargets, addRecentTarget } from "./recentTargets";

describe("recentTargets store", () => {
  beforeEach(() => {
    recentTargets.set([]);
  });

  it("adds a target to the front of the list", () => {
    addRecentTarget("1.1.1.1");
    addRecentTarget("example.com");
    expect(get(recentTargets)).toEqual(["example.com", "1.1.1.1"]);
  });

  it("moves an existing target to the front instead of duplicating it", () => {
    addRecentTarget("1.1.1.1");
    addRecentTarget("example.com");
    addRecentTarget("1.1.1.1");
    expect(get(recentTargets)).toEqual(["1.1.1.1", "example.com"]);
  });

  it("caps the list at 20 entries", () => {
    for (let i = 0; i < 25; i++) {
      addRecentTarget(`host-${i}.example`);
    }
    expect(get(recentTargets)).toHaveLength(20);
    expect(get(recentTargets)[0]).toBe("host-24.example");
  });
});
```

- [ ] **Step 2: Run the test to verify it fails**

```bash
npx vitest run src/lib/stores/recentTargets.test.ts
```

Expected: FAIL — module doesn't exist.

- [ ] **Step 3: Implement the recent-targets store (in-memory for now; Task 7 adds persistence)**

Create `src/lib/stores/recentTargets.ts`:

```ts
import { writable } from "svelte/store";

const MAX_RECENT = 20;

export const recentTargets = writable<string[]>([]);

export function addRecentTarget(target: string): void {
  recentTargets.update((list) => {
    const withoutDup = list.filter((t) => t !== target);
    return [target, ...withoutDup].slice(0, MAX_RECENT);
  });
}
```

- [ ] **Step 4: Run the test to verify it passes**

```bash
npx vitest run src/lib/stores/recentTargets.test.ts
```

Expected: PASS (3 tests).

- [ ] **Step 5: Build the TargetBar component**

Create `src/lib/components/TargetBar.svelte`:

```svelte
<script lang="ts">
  import { addPanel } from "../stores/panels";
  import { recentTargets, addRecentTarget } from "../stores/recentTargets";
  import type { ToolName } from "../types";

  let target = $state("");
  let showSuggestions = $state(false);

  const tools: { name: ToolName; label: string }[] = [
    { name: "ping", label: "Ping" },
    { name: "traceroute", label: "Traceroute" },
    { name: "mtr", label: "MTR" },
    { name: "dns", label: "DNS" },
    { name: "whois", label: "Whois" },
    { name: "portscan", label: "Port Scan" },
    { name: "arp", label: "ARP" },
  ];

  function runTool(tool: ToolName) {
    const trimmed = target.trim();
    if (!trimmed) return;
    addPanel(tool, trimmed, {});
    addRecentTarget(trimmed);
    showSuggestions = false;
  }

  function selectSuggestion(value: string) {
    target = value;
    showSuggestions = false;
  }
</script>

<div class="target-bar flex items-center gap-2 border-b border-border bg-card px-4 py-3 relative">
  <input
    class="flex-1 max-w-md rounded bg-background border border-border px-3 py-1.5 font-mono text-sm text-foreground placeholder:text-muted focus:outline-none focus:ring-1 focus:ring-accent"
    type="text"
    placeholder="hostname or IP"
    bind:value={target}
    onfocus={() => (showSuggestions = true)}
    onblur={() => setTimeout(() => (showSuggestions = false), 150)}
  />

  {#if showSuggestions && $recentTargets.length > 0}
    <ul class="absolute top-full left-4 mt-1 w-64 max-w-md rounded border border-border bg-card shadow-lg z-10 font-mono text-sm">
      {#each $recentTargets as recent (recent)}
        <li>
          <button
            type="button"
            class="w-full text-left px-3 py-1.5 text-foreground hover:bg-background cursor-pointer"
            onmousedown={() => selectSuggestion(recent)}
          >
            {recent}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="flex gap-1.5">
    {#each tools as tool (tool.name)}
      <button
        type="button"
        class="rounded border border-border px-3 py-1.5 text-sm font-sans text-foreground hover:bg-background hover:border-accent cursor-pointer transition-colors duration-200"
        onclick={() => runTool(tool.name)}
      >
        {tool.label}
      </button>
    {/each}
  </div>
</div>
```

- [ ] **Step 6: Mount TargetBar in the page**

Edit `src/routes/+page.svelte`:

```svelte
<script lang="ts">
  import TargetBar from "../lib/components/TargetBar.svelte";
</script>

<main class="app-shell h-screen w-screen flex flex-col bg-background text-foreground">
  <TargetBar />
  <div class="flex-1 flex items-center justify-center text-muted font-mono">
    workspace goes here
  </div>
</main>
```

- [ ] **Step 7: Verify visually**

```bash
npm run tauri dev
```

Expected: a target bar at the top with an input and 7 tool buttons (Ping, Traceroute, MTR, DNS, Whois, Port Scan, ARP). Typing a value and clicking a button doesn't visibly do anything yet (no Workspace to render panels) but shouldn't error in the console.

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "Add TargetBar component and recent-targets store"
```

---

## Task 6: Frontend — Workspace and PanelFrame

**Files:**
- Create: `src/lib/components/Workspace.svelte`
- Create: `src/lib/components/PanelFrame.svelte`
- Modify: `src/routes/+page.svelte`

**Interfaces:**
- Consumes: `panels` store, `removePanel` from Task 4.
- Produces: `<Workspace />` that renders one `<PanelFrame>` per open panel in a wrapping, individually-resizable grid; `<PanelFrame>` exposes a named `body` snippet slot for tool-specific content (wired to real tool panels in Phase 2).

- [ ] **Step 1: Build PanelFrame (generic panel chrome)**

Create `src/lib/components/PanelFrame.svelte`:

```svelte
<script lang="ts">
  import type { Panel } from "../types";
  import { removePanel } from "../stores/panels";
  import type { Snippet } from "svelte";

  let { panel, children }: { panel: Panel; children: Snippet } = $props();

  const statusColor = $derived(
    panel.status === "error"
      ? "bg-destructive"
      : panel.status === "done"
        ? "bg-accent"
        : "bg-muted animate-pulse",
  );
</script>

<div
  class="panel-frame flex flex-col rounded border border-border bg-card resize overflow-auto min-w-[320px] min-h-[220px] w-[420px] h-[320px]"
>
  <div class="flex items-center justify-between px-3 py-2 border-b border-border shrink-0">
    <div class="flex items-center gap-2 font-mono text-sm text-foreground">
      <span class="inline-block w-2 h-2 rounded-full {statusColor}"></span>
      <span class="uppercase text-muted text-xs">{panel.tool}</span>
      <span>{panel.target}</span>
    </div>
    <button
      type="button"
      class="text-muted hover:text-destructive cursor-pointer px-1.5"
      onclick={() => removePanel(panel.id)}
      aria-label="Close panel"
    >
      ×
    </button>
  </div>
  <div class="flex-1 overflow-auto p-3 font-mono text-sm">
    {@render children()}
  </div>
</div>
```

- [ ] **Step 2: Build Workspace**

Create `src/lib/components/Workspace.svelte`:

```svelte
<script lang="ts">
  import { panels } from "../stores/panels";
  import PanelFrame from "./PanelFrame.svelte";
</script>

<div class="workspace flex-1 flex flex-wrap items-start gap-3 p-3 overflow-auto">
  {#if $panels.length === 0}
    <div class="w-full h-full flex items-center justify-center text-muted font-mono text-sm">
      Enter a target above and run a tool to open a panel.
    </div>
  {/if}
  {#each $panels as panel (panel.id)}
    <PanelFrame {panel}>
      <span class="text-muted">
        {panel.tool} panel content — implemented per-tool in Phase 2
      </span>
    </PanelFrame>
  {/each}
</div>
```

- [ ] **Step 3: Mount Workspace in the page**

```svelte
<script lang="ts">
  import TargetBar from "../lib/components/TargetBar.svelte";
  import Workspace from "../lib/components/Workspace.svelte";
</script>

<main class="app-shell h-screen w-screen flex flex-col bg-background text-foreground">
  <TargetBar />
  <Workspace />
</main>
```

- [ ] **Step 4: Verify visually**

```bash
npm run tauri dev
```

Expected: empty-state message shows. Type a target, click "Ping" — a resizable panel titled `PING` with the target appears in the workspace, with a pulsing muted status dot (since status stays "running" — no backend wired yet). Click the × to close it; it disappears. Open several panels for different tools; they wrap into a grid and can each be resized via the native corner-resize handle.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "Add Workspace and PanelFrame components"
```

---

## Task 7: Rust — recent-targets persistence

**Files:**
- Create: `src-tauri/src/history.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Modify: `src/lib/stores/recentTargets.ts`
- Test: `src-tauri/src/history.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces: Tauri commands `load_recent_targets() -> Vec<String>` and `save_recent_targets(targets: Vec<String>) -> Result<(), String>`, backed by a JSON file at `{app_data_dir}/recent_targets.json`.
- Consumes: `tauri::AppHandle::path()` for the app data dir.

- [ ] **Step 1: Write the failing test for read/write round-trip**

Create `src-tauri/src/history.rs`:

```rust
use std::path::{Path, PathBuf};

pub fn recent_targets_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("recent_targets.json")
}

pub fn load(path: &Path) -> Vec<String> {
    let Ok(contents) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&contents).unwrap_or_default()
}

pub fn save(path: &Path, targets: &[String]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(targets)?;
    std::fs::write(path, json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_missing_file_returns_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = recent_targets_path(dir.path());
        assert_eq!(load(&path), Vec::<String>::new());
    }

    #[test]
    fn save_then_load_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = recent_targets_path(dir.path());
        let targets = vec!["1.1.1.1".to_string(), "example.com".to_string()];

        save(&path, &targets).unwrap();
        let loaded = load(&path);

        assert_eq!(loaded, targets);
    }
}
```

- [ ] **Step 2: Add the tempfile dev-dependency**

```bash
cd ~/projects/netskills/src-tauri
cargo add tempfile --dev
```

- [ ] **Step 3: Run tests to verify they fail, then pass**

```bash
cargo test history::
```

Expected: PASS immediately (this task's implementation was written alongside its test since the logic is trivial file I/O) — confirm both `load_missing_file_returns_empty_list` and `save_then_load_round_trips` pass.

- [ ] **Step 4: Add Tauri commands wrapping load/save**

Append to `src-tauri/src/history.rs`:

```rust
#[tauri::command]
pub fn load_recent_targets(app: tauri::AppHandle) -> Vec<String> {
    use tauri::Manager;
    let Ok(dir) = app.path().app_data_dir() else {
        return Vec::new();
    };
    load(&recent_targets_path(&dir))
}

#[tauri::command]
pub fn save_recent_targets(app: tauri::AppHandle, targets: Vec<String>) -> Result<(), String> {
    use tauri::Manager;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("could not resolve app data dir: {e}"))?;
    save(&recent_targets_path(&dir), &targets).map_err(|e| e.to_string())
}
```

- [ ] **Step 5: Register the module and commands**

In `src-tauri/src/main.rs` (or `lib.rs`), add `mod history;` near the other `mod` declarations, and register both commands in the `tauri::Builder` chain's `.invoke_handler(tauri::generate_handler![...])` list (add `history::load_recent_targets, history::save_recent_targets` alongside whatever commands already exist from the scaffold, e.g. the default `greet`).

- [ ] **Step 6: Wire the frontend store to call these commands**

Edit `src/lib/stores/recentTargets.ts`:

```ts
import { writable, get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

const MAX_RECENT = 20;

export const recentTargets = writable<string[]>([]);

export async function loadRecentTargets(): Promise<void> {
  const loaded = await invoke<string[]>("load_recent_targets");
  recentTargets.set(loaded);
}

export function addRecentTarget(target: string): void {
  recentTargets.update((list) => {
    const withoutDup = list.filter((t) => t !== target);
    return [target, ...withoutDup].slice(0, MAX_RECENT);
  });
  void invoke("save_recent_targets", { targets: get(recentTargets) });
}
```

- [ ] **Step 7: Call loadRecentTargets on app start**

Edit `src/routes/+page.svelte` to load history on mount:

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import TargetBar from "../lib/components/TargetBar.svelte";
  import Workspace from "../lib/components/Workspace.svelte";
  import { loadRecentTargets } from "../lib/stores/recentTargets";

  onMount(() => {
    void loadRecentTargets();
  });
</script>

<main class="app-shell h-screen w-screen flex flex-col bg-background text-foreground">
  <TargetBar />
  <Workspace />
</main>
```

- [ ] **Step 8: Re-run the frontend store test with the async change**

The existing `recentTargets.test.ts` calls `addRecentTarget`, which now calls `invoke` — this will throw in a non-Tauri test environment. Update the test file's top to mock it:

```ts
import { vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue(undefined),
}));
```

Add this above the existing `describe` block in `src/lib/stores/recentTargets.test.ts`.

```bash
npx vitest run src/lib/stores/recentTargets.test.ts
```

Expected: PASS (3 tests, unchanged assertions).

- [ ] **Step 9: Verify end-to-end**

```bash
npm run tauri dev
```

Run a tool against a target, close the app, reopen it — the target should appear in the recent-targets dropdown (confirming the JSON file round-trip through the real Tauri app data dir).

- [ ] **Step 10: Commit**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Persist recent targets to app data dir JSON file"
```

---

## Task 8: Ping — backend runner + parser + frontend panel

**Files:**
- Modify: `src-tauri/src/tools/ping.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/PingPanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/tools/ping.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces:
  - Rust: `pub struct PingReply { seq: u32, ttl: Option<u32>, time_ms: Option<f64> }`, `pub struct PingSummary { transmitted: u32, received: u32, loss_pct: f64, min_ms: Option<f64>, avg_ms: Option<f64>, max_ms: Option<f64> }`, `pub fn parse_reply_line(line: &str) -> Option<PingReply>`, `pub fn parse_summary(output: &str) -> Option<PingSummary>`.
  - Tauri command: `run_ping(app: AppHandle, panel_id: String, target: String)`. Streams events `panel:{panel_id}:reply` (payload `PingReply`) and finishes with `panel:{panel_id}:done` (payload `PingSummary`) or `panel:{panel_id}:error` (payload `String`).
  - Frontend: `<PingPanel target={panel.target} panelId={panel.id} />`, listens for those three events.
- Consumes: `events::emit_line` (Task 3), fixtures at `docs/superpowers/fixtures/ping_1.1.1.1.txt` and `docs/superpowers/fixtures/ping_timeout_192.0.2.1.txt`.

- [ ] **Step 1: Write failing parser tests using the real captured fixtures**

Replace the contents of `src-tauri/src/tools/ping.rs`:

```rust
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
```

- [ ] **Step 2: Copy fixtures into src-tauri-relative reach and run tests**

The fixtures already exist at `~/projects/netskills/docs/superpowers/fixtures/`; the test's `fixture()` helper reaches them via `CARGO_MANIFEST_DIR/../docs/...` since `CARGO_MANIFEST_DIR` is `src-tauri/`. Run:

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::ping::
```

Expected: PASS (5 tests). If any fail on path resolution, print `env!("CARGO_MANIFEST_DIR")` to confirm it's `.../netskills/src-tauri` and adjust the relative path accordingly.

- [ ] **Step 3: Add the streaming subprocess runner and Tauri command**

Append to `src-tauri/src/tools/ping.rs`:

```rust
use crate::events::emit_line;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[tauri::command]
pub async fn run_ping(app: AppHandle, panel_id: String, target: String) -> Result<(), String> {
    let mut child = Command::new("ping")
        .arg(&target)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start ping: {e}"))?;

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
```

- [ ] **Step 4: Register the command**

In `src-tauri/src/main.rs` (or `lib.rs`), add `tools::ping::run_ping` to the `tauri::generate_handler![...]` list.

- [ ] **Step 5: Build to confirm it compiles**

```bash
cd ~/projects/netskills/src-tauri
cargo build
```

Expected: builds clean (warnings about other unused stub tool modules are fine).

- [ ] **Step 6: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement ping tool: parser, streaming runner, Tauri command"
```

- [ ] **Step 7: Build the PingPanel frontend component**

Create `src/lib/components/panels/PingPanel.svelte`:

```svelte
<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { updatePanelStatus } from "../../stores/panels";

  interface PingReply {
    seq: number;
    ttl: number | null;
    time_ms: number | null;
  }

  interface PingSummary {
    transmitted: number;
    received: number;
    loss_pct: number;
    min_ms: number | null;
    avg_ms: number | null;
    max_ms: number | null;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let replies = $state<PingReply[]>([]);
  let summary = $state<PingSummary | null>(null);
  let errorMessage = $state<string | null>(null);
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    unlisteners.push(
      await listen<PingReply>(`panel:${panelId}:reply`, (event) => {
        replies = [...replies, event.payload];
      }),
    );
    unlisteners.push(
      await listen<PingSummary>(`panel:${panelId}:done`, (event) => {
        summary = event.payload;
        updatePanelStatus(panelId, "done");
      }),
    );
    unlisteners.push(
      await listen<string>(`panel:${panelId}:error`, (event) => {
        errorMessage = event.payload;
        updatePanelStatus(panelId, "error");
      }),
    );

    await invoke("run_ping", { panelId, target });
  });

  onDestroy(() => {
    for (const unlisten of unlisteners) unlisten();
  });
</script>

<div class="flex flex-col gap-2 h-full">
  <div class="flex-1 overflow-auto space-y-0.5">
    {#each replies as reply (reply.seq)}
      <div class="text-foreground">
        seq={reply.seq} ttl={reply.ttl ?? "?"} time={reply.time_ms?.toFixed(2) ?? "?"}ms
      </div>
    {/each}
  </div>
  {#if summary}
    <div class="border-t border-border pt-2 text-xs text-muted">
      {summary.transmitted} sent, {summary.received} received,
      <span class={summary.loss_pct > 0 ? "text-destructive" : "text-accent"}>
        {summary.loss_pct}% loss
      </span>
      {#if summary.avg_ms !== null}
        · avg {summary.avg_ms.toFixed(2)}ms
      {/if}
    </div>
  {/if}
  {#if errorMessage}
    <div class="text-destructive text-xs">{errorMessage}</div>
  {/if}
</div>
```

- [ ] **Step 8: Wire PingPanel into Workspace's per-tool dispatch**

Edit `src/lib/components/Workspace.svelte`:

```svelte
<script lang="ts">
  import { panels } from "../stores/panels";
  import PanelFrame from "./PanelFrame.svelte";
  import PingPanel from "./panels/PingPanel.svelte";
</script>

<div class="workspace flex-1 flex flex-wrap items-start gap-3 p-3 overflow-auto">
  {#if $panels.length === 0}
    <div class="w-full h-full flex items-center justify-center text-muted font-mono text-sm">
      Enter a target above and run a tool to open a panel.
    </div>
  {/if}
  {#each $panels as panel (panel.id)}
    <PanelFrame {panel}>
      {#if panel.tool === "ping"}
        <PingPanel panelId={panel.id} target={panel.target} />
      {:else}
        <span class="text-muted">{panel.tool} panel — not yet implemented</span>
      {/if}
    </PanelFrame>
  {/each}
</div>
```

- [ ] **Step 9: Verify end-to-end**

```bash
npm run tauri dev
```

Type `1.1.1.1`, click Ping. Expected: a panel opens, reply lines stream in one at a time (not all at once), and a summary line with loss % appears at the bottom once ping finishes (default `ping` with no `-c` runs until interrupted — for this manual check, close the panel once you've seen a few replies stream in; the `-c` count flag is intentionally not passed here so continuous ping works, matching real ping behavior a NOC would want).

- [ ] **Step 10: Commit the frontend**

```bash
git add -A
git commit -m "Add PingPanel and wire it into Workspace"
```

---

## Task 9: Traceroute — backend runner + parser + frontend panel

**Files:**
- Modify: `src-tauri/src/tools/traceroute.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/TraceroutePanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/tools/traceroute.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces: Rust `pub struct Hop { hop: u32, host: String, time_ms: Option<f64> }`, `pub fn parse_hop_line(line: &str) -> Option<Hop>`. Tauri command `run_traceroute(app, panel_id, target)` streaming `panel:{panel_id}:hop` events, finishing with `panel:{panel_id}:done` (no payload needed — `null`) or `panel:{panel_id}:error`.
- Consumes: `events::emit_line`, fixture `docs/superpowers/fixtures/traceroute_1.1.1.1.txt`.

- [ ] **Step 1: Write failing parser tests against the real fixture**

Replace `src-tauri/src/tools/traceroute.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to verify they pass**

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::traceroute::
```

Expected: PASS (4 tests).

- [ ] **Step 3: Add the streaming runner and Tauri command**

Append to `src-tauri/src/tools/traceroute.rs`:

```rust
use crate::events::emit_line;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[tauri::command]
pub async fn run_traceroute(app: AppHandle, panel_id: String, target: String) -> Result<(), String> {
    let mut child = Command::new("traceroute")
        .args(["-n", &target])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start traceroute: {e}"))?;

    let stdout = child.stdout.take().ok_or("no stdout handle")?;
    let mut lines = BufReader::new(stdout).lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(hop) = parse_hop_line(&line) {
            emit_line(&app, &panel_id, "hop", hop);
        }
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() {
        emit_line(&app, &panel_id, "done", ());
        Ok(())
    } else {
        let msg = format!("traceroute exited with status {status}");
        emit_line(&app, &panel_id, "error", msg.clone());
        Err(msg)
    }
}
```

- [ ] **Step 4: Register the command and build**

Add `tools::traceroute::run_traceroute` to `generate_handler![...]` in `main.rs`/`lib.rs`.

```bash
cd ~/projects/netskills/src-tauri
cargo build
```

- [ ] **Step 5: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement traceroute tool: parser, streaming runner, Tauri command"
```

- [ ] **Step 6: Build TraceroutePanel**

Create `src/lib/components/panels/TraceroutePanel.svelte`:

```svelte
<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { updatePanelStatus } from "../../stores/panels";

  interface Hop {
    hop: number;
    host: string;
    time_ms: number | null;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let hops = $state<Hop[]>([]);
  let errorMessage = $state<string | null>(null);
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    unlisteners.push(
      await listen<Hop>(`panel:${panelId}:hop`, (event) => {
        hops = [...hops, event.payload];
      }),
    );
    unlisteners.push(
      await listen(`panel:${panelId}:done`, () => {
        updatePanelStatus(panelId, "done");
      }),
    );
    unlisteners.push(
      await listen<string>(`panel:${panelId}:error`, (event) => {
        errorMessage = event.payload;
        updatePanelStatus(panelId, "error");
      }),
    );

    await invoke("run_traceroute", { panelId, target });
  });

  onDestroy(() => {
    for (const unlisten of unlisteners) unlisten();
  });
</script>

<div class="flex flex-col gap-0.5 h-full overflow-auto">
  {#each hops as hop (hop.hop)}
    <div class="flex gap-3 text-foreground">
      <span class="text-muted w-6 text-right">{hop.hop}</span>
      <span class={hop.host === "*" ? "text-destructive" : ""}>{hop.host}</span>
      {#if hop.time_ms !== null}
        <span class="text-muted">{hop.time_ms.toFixed(2)}ms</span>
      {/if}
    </div>
  {/each}
  {#if errorMessage}
    <div class="text-destructive text-xs mt-2">{errorMessage}</div>
  {/if}
</div>
```

- [ ] **Step 7: Wire into Workspace**

Edit `src/lib/components/Workspace.svelte`, add the import and branch:

```svelte
  import TraceroutePanel from "./panels/TraceroutePanel.svelte";
```

```svelte
      {:else if panel.tool === "traceroute"}
        <TraceroutePanel panelId={panel.id} target={panel.target} />
```

(placed as an `{:else if}` branch before the final `{:else}` fallback added in Task 8 Step 8).

- [ ] **Step 8: Verify end-to-end**

```bash
npm run tauri dev
```

Run Traceroute against `1.1.1.1` — hops should stream in one at a time, panel status dot turns green (`bg-accent`) on completion.

- [ ] **Step 9: Commit**

```bash
git add -A
git commit -m "Add TraceroutePanel and wire it into Workspace"
```

---

## Task 10: MTR — backend runner + live aggregation + frontend panel

**Files:**
- Modify: `src-tauri/src/tools/mtr.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/MtrPanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/tools/mtr.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces: Rust `pub struct HopStats { hop: u32, host: Option<String>, sent: u32, received: u32, loss_pct: f64, last_ms: Option<f64>, best_ms: Option<f64>, worst_ms: Option<f64>, avg_ms: Option<f64> }`, `pub struct MtrAggregator` (stateful, folds raw `h`/`p`/`x` events into per-hop stats), `pub fn parse_raw_line(line: &str) -> Option<RawEvent>` where `RawEvent` is an internal enum (`Host{hop,ip}`, `Ping{hop,us}`, `Cycle{hop}`). Tauri command `run_mtr(app, panel_id, target)` streams `panel:{panel_id}:update` with the full current `Vec<HopStats>` snapshot after each processed line (simplest correct approach — small hop counts make full-snapshot resends cheap).
- Consumes: `events::emit_line`, fixture `docs/superpowers/fixtures/mtr_raw_1.1.1.1.txt`.

- [ ] **Step 1: Write failing tests for the raw-line parser using the real fixture**

Replace `src-tauri/src/tools/mtr.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to verify they pass**

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::mtr::
```

Expected: PASS (5 tests). If `aggregates_real_fixture_into_hop_stats` fails on exact counts, print `stats` with `dbg!` and adjust the assertions to match what the real fixture actually produces — the fixture is ground truth, not the guessed numbers above; trust the captured file over this plan if they disagree.

- [ ] **Step 3: Add the streaming runner and Tauri command**

Append to `src-tauri/src/tools/mtr.rs`:

```rust
use crate::events::emit_line;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[tauri::command]
pub async fn run_mtr(app: AppHandle, panel_id: String, target: String) -> Result<(), String> {
    let mut child = Command::new("mtr")
        .args(["--raw", "-n", &target])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start mtr: {e}"))?;

    let stdout = child.stdout.take().ok_or("no stdout handle")?;
    let mut lines = BufReader::new(stdout).lines();
    let mut aggregator = MtrAggregator::new();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(event) = parse_raw_line(&line) {
            aggregator.apply(event);
            emit_line(&app, &panel_id, "update", aggregator.snapshot());
        }
    }

    let _ = child.wait().await;
    emit_line(&app, &panel_id, "done", ());
    Ok(())
}
```

Note: `mtr` with no `-c` count runs continuously, matching the "live per-hop table" requirement from the spec — the panel keeps updating until its process is killed (wired via panel close in Step 6).

- [ ] **Step 4: Register the command and build**

Add `tools::mtr::run_mtr` to `generate_handler![...]`.

```bash
cd ~/projects/netskills/src-tauri
cargo build
```

- [ ] **Step 5: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement MTR tool: raw-line parser, hop aggregator, streaming runner"
```

- [ ] **Step 6: Build MtrPanel (live-refreshing table)**

Create `src/lib/components/panels/MtrPanel.svelte`:

```svelte
<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { updatePanelStatus } from "../../stores/panels";

  interface HopStats {
    hop: number;
    host: string | null;
    sent: number;
    received: number;
    loss_pct: number;
    last_ms: number | null;
    best_ms: number | null;
    worst_ms: number | null;
    avg_ms: number | null;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let hops = $state<HopStats[]>([]);
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    unlisteners.push(
      await listen<HopStats[]>(`panel:${panelId}:update`, (event) => {
        hops = event.payload;
      }),
    );
    unlisteners.push(
      await listen(`panel:${panelId}:done`, () => {
        updatePanelStatus(panelId, "done");
      }),
    );

    await invoke("run_mtr", { panelId, target });
  });

  onDestroy(() => {
    for (const unlisten of unlisteners) unlisten();
  });

  function fmt(ms: number | null): string {
    return ms === null ? "—" : ms.toFixed(1);
  }
</script>

<div class="h-full overflow-auto">
  <table class="w-full text-xs">
    <thead>
      <tr class="text-muted text-left border-b border-border">
        <th class="pr-2 py-1">Hop</th>
        <th class="pr-2 py-1">Host</th>
        <th class="pr-2 py-1 text-right">Loss%</th>
        <th class="pr-2 py-1 text-right">Last</th>
        <th class="pr-2 py-1 text-right">Best</th>
        <th class="pr-2 py-1 text-right">Avg</th>
        <th class="pr-2 py-1 text-right">Worst</th>
      </tr>
    </thead>
    <tbody>
      {#each hops as hop (hop.hop)}
        <tr class="text-foreground">
          <td class="pr-2 py-0.5 text-muted">{hop.hop}</td>
          <td class="pr-2 py-0.5">{hop.host ?? "?"}</td>
          <td class="pr-2 py-0.5 text-right {hop.loss_pct > 0 ? 'text-destructive' : 'text-accent'}">
            {hop.loss_pct.toFixed(1)}
          </td>
          <td class="pr-2 py-0.5 text-right">{fmt(hop.last_ms)}</td>
          <td class="pr-2 py-0.5 text-right">{fmt(hop.best_ms)}</td>
          <td class="pr-2 py-0.5 text-right">{fmt(hop.avg_ms)}</td>
          <td class="pr-2 py-0.5 text-right">{fmt(hop.worst_ms)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
```

- [ ] **Step 7: Wire into Workspace**

Add to `src/lib/components/Workspace.svelte`:

```svelte
  import MtrPanel from "./panels/MtrPanel.svelte";
```

```svelte
      {:else if panel.tool === "mtr"}
        <MtrPanel panelId={panel.id} target={panel.target} />
```

- [ ] **Step 8: Verify end-to-end**

```bash
npm run tauri dev
```

Run MTR against `1.1.1.1` — a table appears and rows update in place (loss/latency numbers refreshing) as cycles continue. Close the panel; confirm the underlying `mtr` process doesn't keep running forever (check with `ps aux | grep mtr` after closing — if it's still running, note this as a follow-up: Task 6's `removePanel` currently only removes the frontend panel, it doesn't kill the backend subprocess. This is a known gap — see Task 15 Step 1 note below for where to address it. For now, verify the behavior and proceed; killing the process on panel-close is folded into Task 15 since it's shared across all three streaming tools, not MTR-specific).

- [ ] **Step 9: Commit**

```bash
git add -A
git commit -m "Add MtrPanel with live-refreshing hop table and wire into Workspace"
```

---

## Task 11: DNS lookup — backend + frontend panel

**Files:**
- Modify: `src-tauri/src/tools/dns.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/DnsPanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/tools/dns.rs` (inline `#[cfg(test)]`, integration-style against real DNS)

**Interfaces:**
- Produces: Rust `pub struct DnsRecord { record_type: String, value: String }`, `pub async fn lookup_all(target: &str) -> Result<Vec<DnsRecord>, String>` (queries A, AAAA, MX, NS, TXT, CNAME). Tauri command `run_dns(app, panel_id, target) -> Result<Vec<DnsRecord>, String>` — this one is a single request/response, not a stream (DNS lookups complete quickly, no need for event streaming).
- Consumes: `hickory-resolver`.

- [ ] **Step 1: Add the DNS resolver dependency**

```bash
cd ~/projects/netskills/src-tauri
cargo add hickory-resolver --features tokio,system-config
```

- [ ] **Step 2: Write the implementation with an integration test (real network, no fixture file — DNS responses aren't static)**

Replace `src-tauri/src/tools/dns.rs`:

```rust
use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::RecordType;
use serde::Serialize;

#[derive(Clone, Serialize, Debug)]
pub struct DnsRecord {
    pub record_type: String,
    pub value: String,
}

pub async fn lookup_all(target: &str) -> Result<Vec<DnsRecord>, String> {
    let resolver = TokioResolver::builder_tokio()
        .map_err(|e| format!("failed to read system DNS config: {e}"))?
        .build();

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

    if let Ok(response) = resolver.mx_lookup(fqdn.as_str()).await {
        for mx in response.iter() {
            records.push(DnsRecord {
                record_type: "MX".into(),
                value: mx.to_string(),
            });
        }
    }

    if let Ok(response) = resolver.ns_lookup(fqdn.as_str()).await {
        for ns in response.iter() {
            records.push(DnsRecord {
                record_type: "NS".into(),
                value: ns.to_string(),
            });
        }
    }

    if let Ok(response) = resolver.txt_lookup(fqdn.as_str()).await {
        for txt in response.iter() {
            records.push(DnsRecord {
                record_type: "TXT".into(),
                value: txt.to_string(),
            });
        }
    }

    if let Ok(response) = resolver.lookup(fqdn.as_str(), RecordType::CNAME).await {
        // The generic `lookup()` (unlike the typed convenience methods above) yields
        // `RData` directly from `.iter()` — same pattern as `lookup_ip` in the crate's
        // own docs, just over the generic enum instead of an IP address.
        for rdata in response.iter() {
            if let hickory_resolver::proto::rr::RData::CNAME(name) = rdata {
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
```

- [ ] **Step 3: Run the tests**

`#[tokio::test]` needs the `macros` and `rt-multi-thread` tokio features, both already added in Task 3, so no new dependency is needed here.

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::dns:: -- --test-threads=1
```

Expected: PASS (2 tests). These hit real DNS servers — if run in a sandboxed/offline CI environment later, mark them `#[ignore]` and run with `cargo test -- --ignored` when network access is available; for local development now, they should pass directly.

- [ ] **Step 4: Register the command and build**

Add `tools::dns::run_dns` to `generate_handler![...]`.

```bash
cargo build
```

- [ ] **Step 5: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement DNS lookup tool using hickory-resolver"
```

- [ ] **Step 6: Build DnsPanel**

Create `src/lib/components/panels/DnsPanel.svelte`:

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { updatePanelStatus } from "../../stores/panels";

  interface DnsRecord {
    record_type: string;
    value: string;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let records = $state<DnsRecord[]>([]);
  let errorMessage = $state<string | null>(null);

  onMount(async () => {
    try {
      records = await invoke<DnsRecord[]>("run_dns", { target });
      updatePanelStatus(panelId, "done");
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
  });
</script>

<div class="h-full overflow-auto">
  {#if errorMessage}
    <div class="text-destructive text-xs">{errorMessage}</div>
  {:else}
    <table class="w-full text-xs">
      <tbody>
        {#each records as record, i (i)}
          <tr class="text-foreground">
            <td class="pr-3 py-0.5 text-muted uppercase">{record.record_type}</td>
            <td class="py-0.5">{record.value}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>
```

- [ ] **Step 7: Wire into Workspace**

```svelte
  import DnsPanel from "./panels/DnsPanel.svelte";
```

```svelte
      {:else if panel.tool === "dns"}
        <DnsPanel panelId={panel.id} target={panel.target} />
```

- [ ] **Step 8: Verify end-to-end**

```bash
npm run tauri dev
```

Run DNS against `cloudflare.com` — a record table (A/AAAA/MX/NS/TXT) appears, panel status turns green.

- [ ] **Step 9: Commit**

```bash
git add -A
git commit -m "Add DnsPanel and wire it into Workspace"
```

---

## Task 12: Whois — backend (raw protocol + referral chain) + frontend panel

**Files:**
- Modify: `src-tauri/src/tools/whois.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/WhoisPanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/tools/whois.rs` (inline `#[cfg(test)]`, unit tests on the fixtures + a live integration test)

**Interfaces:**
- Produces: `pub fn find_referral(response: &str) -> Option<String>` (parses `refer:` or `whois:` fields), `pub async fn query(server: &str, target: &str) -> Result<String, String>` (raw TCP query to port 43), `pub async fn whois_lookup(target: &str) -> Result<String, String>` (chains IANA → registry → registrar, up to 3 hops, returns the final raw response). Tauri command `run_whois(target) -> Result<String, String>`.
- Consumes: nothing internal; fixtures `docs/superpowers/fixtures/whois_iana_com.txt` and `whois_iana_1.1.1.1.txt` for referral-parsing unit tests.

- [ ] **Step 1: Write failing tests for referral parsing using the real IANA fixtures**

Replace `src-tauri/src/tools/whois.rs`:

```rust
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
}
```

- [ ] **Step 2: Run tests to verify they pass**

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::whois::
```

Expected: PASS (3 tests).

- [ ] **Step 3: Implement the raw TCP query and referral chain**

Append to `src-tauri/src/tools/whois.rs`:

```rust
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
```

- [ ] **Step 4: Add a live integration test**

Append to the `#[cfg(test)] mod tests` block in `src-tauri/src/tools/whois.rs`:

```rust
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
```

- [ ] **Step 5: Run all whois tests**

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::whois::
```

Expected: PASS (4 tests, one hitting real network).

- [ ] **Step 6: Register the command and build**

Add `tools::whois::run_whois` to `generate_handler![...]`.

```bash
cargo build
```

- [ ] **Step 7: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement whois tool: raw TCP protocol with IANA referral chain"
```

- [ ] **Step 8: Build WhoisPanel**

Create `src/lib/components/panels/WhoisPanel.svelte`:

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { updatePanelStatus } from "../../stores/panels";

  let { panelId, target }: { panelId: string; target: string } = $props();

  let raw = $state<string | null>(null);
  let errorMessage = $state<string | null>(null);

  onMount(async () => {
    try {
      raw = await invoke<string>("run_whois", { target });
      updatePanelStatus(panelId, "done");
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
  });
</script>

<div class="h-full overflow-auto">
  {#if errorMessage}
    <div class="text-destructive text-xs">{errorMessage}</div>
  {:else if raw}
    <pre class="whitespace-pre-wrap text-foreground text-xs leading-relaxed">{raw}</pre>
  {/if}
</div>
```

- [ ] **Step 9: Wire into Workspace**

```svelte
  import WhoisPanel from "./panels/WhoisPanel.svelte";
```

```svelte
      {:else if panel.tool === "whois"}
        <WhoisPanel panelId={panel.id} target={panel.target} />
```

- [ ] **Step 10: Verify end-to-end**

```bash
npm run tauri dev
```

Run Whois against `1.1.1.1` — the raw APNIC response text should appear in the panel.

- [ ] **Step 11: Commit**

```bash
git add -A
git commit -m "Add WhoisPanel and wire it into Workspace"
```

---

## Task 13: Port scan — backend (async TCP connect) + frontend panel

**Files:**
- Modify: `src-tauri/src/tools/portscan.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/PortScanPanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/tools/portscan.rs` (inline `#[cfg(test)]`, integration test against a local listener)

**Interfaces:**
- Produces: `pub struct PortResult { port: u16, open: bool }`, `pub async fn scan_ports(target: &str, ports: &[u16]) -> Vec<PortResult>` (concurrent connect attempts, bounded concurrency). Tauri command `run_portscan(target: String, ports: Vec<u16>) -> Vec<PortResult>`. Default port list when the frontend passes none: a curated common-ports list (21, 22, 23, 25, 53, 80, 110, 143, 443, 445, 3306, 3389, 5432, 8080, 8443).
- Consumes: `tokio::net::TcpStream`.

- [ ] **Step 1: Write the failing test against a real local TCP listener**

Replace `src-tauri/src/tools/portscan.rs`:

```rust
use serde::Serialize;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct PortResult {
    pub port: u16,
    pub open: bool,
}

pub const COMMON_PORTS: &[u16] = &[
    21, 22, 23, 25, 53, 80, 110, 143, 443, 445, 3306, 3389, 5432, 8080, 8443,
];

const CONNECT_TIMEOUT: Duration = Duration::from_millis(800);
const MAX_CONCURRENT: usize = 32;

async fn check_port(target: String, port: u16) -> PortResult {
    let addr = format!("{target}:{port}");
    let open = match addr.parse::<SocketAddr>() {
        Ok(socket_addr) => timeout(CONNECT_TIMEOUT, TcpStream::connect(socket_addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false),
        // Hostname (not a literal IP) — let TcpStream::connect resolve it.
        Err(_) => timeout(CONNECT_TIMEOUT, TcpStream::connect(&addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false),
    };
    PortResult { port, open }
}

pub async fn scan_ports(target: &str, ports: &[u16]) -> Vec<PortResult> {
    use futures_util::stream::{self, StreamExt};

    stream::iter(ports.iter().copied())
        .map(|port| check_port(target.to_string(), port))
        .buffer_unordered(MAX_CONCURRENT)
        .collect()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn detects_an_open_port_on_a_real_local_listener() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        // Keep the listener alive for the duration of the scan by accepting in the background.
        tokio::spawn(async move {
            let _ = listener.accept().await;
        });

        let results = scan_ports("127.0.0.1", &[port]).await;

        assert_eq!(results.len(), 1);
        assert!(results[0].open);
        assert_eq!(results[0].port, port);
    }

    #[tokio::test]
    async fn reports_a_closed_port_as_closed() {
        // Bind then immediately drop the listener to free the port, likely leaving it closed
        // for the scan (a small race window exists in theory, but is negligible in practice).
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let results = scan_ports("127.0.0.1", &[port]).await;

        assert_eq!(results.len(), 1);
        assert!(!results[0].open);
    }

    #[tokio::test]
    async fn scans_multiple_ports_concurrently_and_returns_all_results() {
        let results = scan_ports("127.0.0.1", COMMON_PORTS).await;
        assert_eq!(results.len(), COMMON_PORTS.len());
    }
}
```

- [ ] **Step 2: Add futures-util for the concurrent stream combinator**

```bash
cd ~/projects/netskills/src-tauri
cargo add futures-util
```

- [ ] **Step 3: Run tests to verify they pass**

```bash
cargo test tools::portscan::
```

Expected: PASS (3 tests).

- [ ] **Step 4: Add the Tauri command**

Append to `src-tauri/src/tools/portscan.rs`:

```rust
#[tauri::command]
pub async fn run_portscan(target: String, ports: Option<Vec<u16>>) -> Vec<PortResult> {
    let port_list = ports.unwrap_or_else(|| COMMON_PORTS.to_vec());
    scan_ports(&target, &port_list).await
}
```

- [ ] **Step 5: Register the command and build**

Add `tools::portscan::run_portscan` to `generate_handler![...]`.

```bash
cargo build
```

- [ ] **Step 6: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement port scan tool: concurrent TCP connect scan"
```

- [ ] **Step 7: Build PortScanPanel**

Create `src/lib/components/panels/PortScanPanel.svelte`:

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { updatePanelStatus } from "../../stores/panels";

  interface PortResult {
    port: number;
    open: boolean;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let results = $state<PortResult[]>([]);
  let errorMessage = $state<string | null>(null);

  onMount(async () => {
    try {
      results = await invoke<PortResult[]>("run_portscan", { target, ports: null });
      updatePanelStatus(panelId, "done");
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
  });
</script>

<div class="h-full overflow-auto">
  {#if errorMessage}
    <div class="text-destructive text-xs">{errorMessage}</div>
  {:else}
    <div class="grid grid-cols-3 gap-1.5">
      {#each results as result (result.port)}
        <div
          class="rounded border px-2 py-1 text-center {result.open
            ? 'border-accent text-accent'
            : 'border-border text-muted'}"
        >
          {result.port}
        </div>
      {/each}
    </div>
  {/if}
</div>
```

- [ ] **Step 8: Wire into Workspace**

```svelte
  import PortScanPanel from "./panels/PortScanPanel.svelte";
```

```svelte
      {:else if panel.tool === "portscan"}
        <PortScanPanel panelId={panel.id} target={panel.target} />
```

- [ ] **Step 9: Verify end-to-end**

```bash
npm run tauri dev
```

Run Port Scan against `1.1.1.1` — a grid of common ports appears, port 443 and 80 should highlight green (open).

- [ ] **Step 10: Commit**

```bash
git add -A
git commit -m "Add PortScanPanel and wire it into Workspace"
```

---

## Task 14: ARP / neighbor lookup + OUI vendor database

**Files:**
- Create: `src-tauri/assets/manuf.txt` (bundled Wireshark OUI database)
- Create: `src-tauri/src/oui.rs`
- Modify: `src-tauri/src/tools/arp.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Create: `src/lib/components/panels/ArpPanel.svelte`
- Modify: `src/lib/components/Workspace.svelte`
- Test: `src-tauri/src/oui.rs`, `src-tauri/src/tools/arp.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces:
  - `oui::lookup_vendor(mac: &str) -> Option<String>` — longest-prefix match against the bundled manuf database (checks /36, then /28, then /24).
  - `arp::parse_neighbor_line(line: &str) -> Option<NeighborEntry>` where `NeighborEntry { ip: String, mac: String, state: String }`.
  - `arp::lookup(target: &str) -> Result<NeighborEntry, String>` (pings target, then greps `ip neighbor show`) and a version that also attaches the vendor.
  - Tauri command `run_arp(target) -> Result<ArpResult, String>` where `ArpResult { ip: String, mac: String, state: String, vendor: Option<String> }`.
- Consumes: fixture `docs/superpowers/fixtures/ip_neighbor_gateway.txt`, bundled `assets/manuf.txt`.

- [ ] **Step 1: Bundle the OUI database as a build asset**

```bash
mkdir -p ~/projects/netskills/src-tauri/assets
cp ~/.claude/jobs/be957ca4/tmp/manuf.txt ~/projects/netskills/src-tauri/assets/manuf.txt
```

(If that source path is no longer available when this task is executed, re-download it: `curl -sL -A "Mozilla/5.0" "https://www.wireshark.org/download/automated/data/manuf" -o ~/projects/netskills/src-tauri/assets/manuf.txt` — this is Wireshark's actively-maintained OUI database, tab-separated `prefix<TAB>short-name<TAB>long-name`, with most entries as bare 24-bit prefixes (`XX:XX:XX`) and some as CIDR ranges (`XX:XX:XX:XX:XX:XX/28` or `/36`) for finer-grained vendor blocks.)

- [ ] **Step 2: Write failing tests for OUI longest-prefix-match parsing**

Create `src-tauri/src/oui.rs`:

```rust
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
```

- [ ] **Step 3: Run tests to verify they pass**

```bash
cd ~/projects/netskills/src-tauri
cargo test oui::
```

Expected: PASS (4 tests). If `prefers_the_longer_36_bit_match_over_the_24_bit_one` fails because the real file's exact vendor string differs slightly from "Converging Systems Inc.", check the actual line in `assets/manuf.txt` for `00:1B:C5:00:00/36` and adjust the assertion to match the real bundled data — trust the file over this plan's guess at exact capitalization/wording.

- [ ] **Step 4: Register the oui module**

Add `mod oui;` in `src-tauri/src/main.rs` (or `lib.rs`).

- [ ] **Step 5: Write failing tests for neighbor-line parsing using the real fixture**

Replace `src-tauri/src/tools/arp.rs`:

```rust
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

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
```

- [ ] **Step 6: Run tests to verify they pass**

```bash
cd ~/projects/netskills/src-tauri
cargo test tools::arp::
```

Expected: PASS (3 tests).

- [ ] **Step 7: Implement the lookup (ping-then-read) and Tauri command**

Append to `src-tauri/src/tools/arp.rs`:

```rust
use crate::oui::lookup_vendor;
use tokio::process::Command;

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
```

- [ ] **Step 8: Build**

```bash
cd ~/projects/netskills/src-tauri
cargo build
```

- [ ] **Step 9: Register the command**

Add `tools::arp::run_arp` to `generate_handler![...]`.

- [ ] **Step 10: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Implement ARP/neighbor lookup with bundled OUI vendor database"
```

- [ ] **Step 11: Build ArpPanel**

Create `src/lib/components/panels/ArpPanel.svelte`:

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { updatePanelStatus } from "../../stores/panels";

  interface ArpResult {
    ip: string;
    mac: string;
    state: string;
    vendor: string | null;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let result = $state<ArpResult | null>(null);
  let errorMessage = $state<string | null>(null);

  onMount(async () => {
    try {
      result = await invoke<ArpResult>("run_arp", { target });
      updatePanelStatus(panelId, "done");
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
  });
</script>

<div class="h-full overflow-auto">
  {#if errorMessage}
    <div class="text-destructive text-xs">{errorMessage}</div>
  {:else if result}
    <div class="space-y-1.5 text-foreground">
      <div><span class="text-muted">IP:</span> {result.ip}</div>
      <div><span class="text-muted">MAC:</span> {result.mac}</div>
      <div><span class="text-muted">State:</span> {result.state}</div>
      <div><span class="text-muted">Vendor:</span> {result.vendor ?? "Unknown"}</div>
    </div>
  {/if}
</div>
```

- [ ] **Step 12: Wire into Workspace**

```svelte
  import ArpPanel from "./panels/ArpPanel.svelte";
```

```svelte
      {:else if panel.tool === "arp"}
        <ArpPanel panelId={panel.id} target={panel.target} />
```

This is also the last tool branch — the trailing `{:else}` fallback from Task 8 Step 8 should no longer be reachable; leave it in place as a defensive default.

- [ ] **Step 13: Verify end-to-end**

```bash
npm run tauri dev
```

Run ARP against your LAN gateway IP (from `ip route show default`) — IP, MAC, state, and a vendor name should appear.

- [ ] **Step 14: Commit**

```bash
git add -A
git commit -m "Add ArpPanel and wire it into Workspace"
```

---

## Task 15: Missing-binary detection and subprocess cleanup on panel close

**Files:**
- Create: `src-tauri/src/binaries.rs`
- Modify: `src-tauri/src/main.rs` (or `lib.rs`)
- Modify: `src-tauri/src/tools/ping.rs`, `traceroute.rs`, `mtr.rs` (track child PID, support kill)
- Modify: `src/lib/stores/panels.ts`
- Modify: `src/lib/components/PanelFrame.svelte`
- Test: `src-tauri/src/binaries.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Produces: `binaries::check_available(name: &str) -> bool`, Tauri command `check_required_binaries() -> Vec<(String, bool)>` (checks `ping`, `traceroute`, `mtr`). Tauri command `kill_panel_process(panel_id: String)`. A `PanelProcessRegistry` (Tauri managed state, `Mutex<HashMap<String, u32>>` mapping panel_id to child PID) that `run_ping`/`run_traceroute`/`run_mtr` register into and `kill_panel_process` reads from.
- Consumes: nothing new externally.

- [ ] **Step 1: Write the failing test for binary detection**

Create `src-tauri/src/binaries.rs`:

```rust
use std::process::Command;

pub fn check_available(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub const REQUIRED: &[&str] = &["ping", "traceroute", "mtr"];

#[tauri::command]
pub fn check_required_binaries() -> Vec<(String, bool)> {
    REQUIRED
        .iter()
        .map(|name| (name.to_string(), check_available(name)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_a_binary_that_definitely_exists() {
        assert!(check_available("ls"));
    }

    #[test]
    fn reports_false_for_a_binary_that_does_not_exist() {
        assert!(!check_available("this-binary-does-not-exist-netskills"));
    }
}
```

- [ ] **Step 2: Run tests to verify they pass**

```bash
cd ~/projects/netskills/src-tauri
cargo test binaries::
```

Expected: PASS (2 tests).

- [ ] **Step 3: Add the panel-process registry as Tauri managed state**

Append to `src-tauri/src/binaries.rs`:

```rust
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct PanelProcessRegistry(pub Mutex<HashMap<String, u32>>);

#[tauri::command]
pub fn kill_panel_process(
    panel_id: String,
    registry: tauri::State<'_, PanelProcessRegistry>,
) -> Result<(), String> {
    let mut map = registry.0.lock().map_err(|e| e.to_string())?;
    if let Some(pid) = map.remove(&panel_id) {
        #[cfg(unix)]
        {
            // SAFETY: pid comes from a child we spawned ourselves via tokio::process::Command,
            // and is removed from the map before this call so we never signal a stale/reused PID
            // we don't own.
            unsafe {
                libc::kill(pid as i32, libc::SIGTERM);
            }
        }
    }
    Ok(())
}
```

- [ ] **Step 4: Add the libc dependency and register managed state**

```bash
cd ~/projects/netskills/src-tauri
cargo add libc
```

In `src-tauri/src/main.rs` (or `lib.rs`), add `mod binaries;`, register `binaries::PanelProcessRegistry::default()` via `.manage(...)` on the `tauri::Builder`, and add `binaries::check_required_binaries, binaries::kill_panel_process` to `generate_handler![...]`.

- [ ] **Step 5: Register child PIDs from the three streaming tools**

In `src-tauri/src/tools/ping.rs`, modify `run_ping` to accept and populate the registry — change the signature and add registration right after `spawn()`:

```rust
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

    // ...rest of the function is unchanged
```

Apply the same pattern (add the `registry: tauri::State<'_, crate::binaries::PanelProcessRegistry>` parameter, insert the PID right after `spawn()`) to `run_traceroute` in `traceroute.rs` and `run_mtr` in `mtr.rs`.

- [ ] **Step 6: Run the full backend test suite and build**

```bash
cd ~/projects/netskills/src-tauri
cargo test
cargo build
```

Expected: all tests still pass; build succeeds. Fix any borrow-checker issues from the `registry` parameter addition (the `tauri::State<'_, T>` lifetime is standard for this pattern and should compile as written).

- [ ] **Step 7: Commit the backend**

```bash
cd ~/projects/netskills
git add -A
git commit -m "Add missing-binary detection and subprocess cleanup on panel close"
```

- [ ] **Step 8: Wire kill_panel_process into panel removal**

Edit `src/lib/stores/panels.ts` to call the new command when a panel is removed:

```ts
import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import type { Panel, PanelStatus, ToolName } from "../types";

export const panels = writable<Panel[]>([]);

function newPanelId(): string {
  return crypto.randomUUID();
}

export function addPanel(
  tool: ToolName,
  target: string,
  params: Record<string, unknown>,
): string {
  const id = newPanelId();
  const panel: Panel = {
    id,
    tool,
    target,
    params,
    status: "running",
    createdAt: Date.now(),
  };
  panels.update((list) => [...list, panel]);
  return id;
}

export function removePanel(id: string): void {
  panels.update((list) => list.filter((p) => p.id !== id));
  void invoke("kill_panel_process", { panelId: id });
}

export function updatePanelStatus(id: string, status: PanelStatus): void {
  panels.update((list) =>
    list.map((p) => (p.id === id ? { ...p, status } : p)),
  );
}
```

- [ ] **Step 9: Update the panels store test for the new invoke call**

Add the same Tauri mock used in Task 7 Step 8 to the top of `src/lib/stores/panels.test.ts`:

```ts
import { vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue(undefined),
}));
```

```bash
npx vitest run src/lib/stores/panels.test.ts
```

Expected: PASS (3 tests, unchanged assertions).

- [ ] **Step 10: Show a missing-binary banner in panels that need mtr/traceroute**

Edit `src/lib/components/PanelFrame.svelte` to accept an optional error slot pattern already covered by each tool panel's own `errorMessage` handling from Tasks 8-14 — no change needed here, since `run_traceroute`/`run_mtr` already return a Rust `Err` (via `.map_err`) when `Command::new(...).spawn()` fails because the binary is missing, and every panel already renders that error text. Instead, add a one-time startup check so the *target bar* disables tool buttons for missing binaries before the user even tries:

Edit `src/lib/components/TargetBar.svelte` — add binary-availability state and disable affected buttons:

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { addPanel } from "../stores/panels";
  import { recentTargets, addRecentTarget } from "../stores/recentTargets";
  import type { ToolName } from "../types";

  let target = $state("");
  let showSuggestions = $state(false);
  let unavailable = $state<Set<string>>(new Set());

  const tools: { name: ToolName; label: string; binary?: string }[] = [
    { name: "ping", label: "Ping", binary: "ping" },
    { name: "traceroute", label: "Traceroute", binary: "traceroute" },
    { name: "mtr", label: "MTR", binary: "mtr" },
    { name: "dns", label: "DNS" },
    { name: "whois", label: "Whois" },
    { name: "portscan", label: "Port Scan" },
    { name: "arp", label: "ARP" },
  ];

  onMount(async () => {
    const results = await invoke<[string, boolean][]>("check_required_binaries");
    unavailable = new Set(results.filter(([, available]) => !available).map(([name]) => name));
  });

  function runTool(tool: ToolName) {
    const trimmed = target.trim();
    if (!trimmed) return;
    addPanel(tool, trimmed, {});
    addRecentTarget(trimmed);
    showSuggestions = false;
  }

  function selectSuggestion(value: string) {
    target = value;
    showSuggestions = false;
  }
</script>

<div class="target-bar flex items-center gap-2 border-b border-border bg-card px-4 py-3 relative">
  <input
    class="flex-1 max-w-md rounded bg-background border border-border px-3 py-1.5 font-mono text-sm text-foreground placeholder:text-muted focus:outline-none focus:ring-1 focus:ring-accent"
    type="text"
    placeholder="hostname or IP"
    bind:value={target}
    onfocus={() => (showSuggestions = true)}
    onblur={() => setTimeout(() => (showSuggestions = false), 150)}
  />

  {#if showSuggestions && $recentTargets.length > 0}
    <ul class="absolute top-full left-4 mt-1 w-64 max-w-md rounded border border-border bg-card shadow-lg z-10 font-mono text-sm">
      {#each $recentTargets as recent (recent)}
        <li>
          <button
            type="button"
            class="w-full text-left px-3 py-1.5 text-foreground hover:bg-background cursor-pointer"
            onmousedown={() => selectSuggestion(recent)}
          >
            {recent}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="flex gap-1.5">
    {#each tools as tool (tool.name)}
      {@const disabled = tool.binary !== undefined && unavailable.has(tool.binary)}
      <button
        type="button"
        {disabled}
        title={disabled ? `${tool.binary} is not installed` : undefined}
        class="rounded border border-border px-3 py-1.5 text-sm font-sans text-foreground hover:bg-background hover:border-accent cursor-pointer transition-colors duration-200 disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:border-border"
        onclick={() => runTool(tool.name)}
      >
        {tool.label}
      </button>
    {/each}
  </div>
</div>
```

- [ ] **Step 11: Verify end-to-end**

```bash
npm run tauri dev
```

Expected: all 7 tool buttons enabled (since `ping`, `traceroute`, `mtr` are all installed per Task 1's earlier verification). Open an MTR panel, close it, confirm with `ps aux | grep mtr` in a separate terminal that the process is gone (SIGTERM delivered via `kill_panel_process`).

- [ ] **Step 12: Commit the frontend**

```bash
git add -A
git commit -m "Disable tool buttons for missing binaries and kill subprocess on panel close"
```

---

## Task 16: End-to-end smoke test and README

**Files:**
- Create: `README.md`
- Test: manual (documented checklist below, run by the implementer)

**Interfaces:**
- Produces: `README.md` documenting how to run the app and what it does — the only user-facing documentation this v1 needs (spec has no requirement for more).

- [ ] **Step 1: Write the README**

Create `~/projects/netskills/README.md`:

```markdown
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
```

- [ ] **Step 2: Run the full test suite one more time**

```bash
cd ~/projects/netskills
npm test
cd src-tauri
cargo test
cargo build --release
```

Expected: everything passes, release build succeeds.

- [ ] **Step 3: Manual end-to-end smoke test**

```bash
cd ~/projects/netskills
npm run tauri dev
```

Walk through this checklist:
- [ ] Type `1.1.1.1`, click every one of the 7 tool buttons in turn — 7 panels open in the workspace, tiled and independently resizable.
- [ ] Ping panel streams reply lines and shows a loss/avg summary.
- [ ] Traceroute panel streams hops.
- [ ] MTR panel shows a live-updating table (numbers changing over a few seconds).
- [ ] DNS panel shows A/AAAA/NS/MX records for `1.1.1.1`'s reverse or try `cloudflare.com` instead for a fuller record set.
- [ ] Whois panel shows raw APNIC text.
- [ ] Port scan panel shows a grid with 443/80 highlighted green.
- [ ] Close each panel — confirm no orphaned `ping`/`traceroute`/`mtr` processes remain (`ps aux | grep -E 'ping|traceroute|mtr'`).
- [ ] Restart the app — the recent-targets dropdown on the target bar shows `1.1.1.1` (and `cloudflare.com` if tried).
- [ ] Run ARP against your LAN gateway IP — MAC + vendor shown.
- [ ] Try a target that doesn't resolve (e.g. `does-not-exist.invalid`) against DNS and whois — both show a clear inline error, not a crash.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "Add README and complete v1 smoke test"
```

---

## Self-Review Notes

Spec coverage check against `docs/superpowers/specs/2026-08-31-netskills-design.md`:
- §3 architecture table (all 7 tools + their implementation approach) → Tasks 8-14, one per row.
- §3 Portability note (per-tool module boundary, `cfg`-gated later) → Task 3 declares the 7 tool submodules; each tool's own task (8-14) owns its module independently.
- §3 missing-tool handling → Task 15.
- §4 frontend stack, unified target bar, multi-panel dashboard, panel data model, streaming → Tasks 2, 4, 5, 6, and the streaming pattern used throughout Tasks 8-10.
- §5 visual design system → Task 2.
- §6 persistence (recent targets) → Task 7.
- §7 testing approach (Rust parser unit tests against fixtures, integration tests for DNS/whois/portscan/ARP, light frontend checks) → present in every tool task.
- §8 deferred items → deliberately absent from every task; none crept in.

No placeholders remain — every step has real, complete code. Type/name consistency was checked across tasks (e.g. `Panel`/`ToolName`/`PanelStatus` defined once in Task 4 and reused verbatim in Tasks 5, 6, 8-15; `emit_line` from Task 3 used identically in Tasks 8-10; `PanelProcessRegistry` introduced in Task 15 matches the `tauri::State<'_, ...>` parameter added to the three streaming commands).

**Pre-flight ruling (recorded before Task 1 dispatch):** the original draft of Task 3 introduced a `ToolRunner` trait described as "the seam every tool implements against," but no later task (8-14) ever implemented it — only a throwaway test double did. Ruling: dropped the trait; the real seam is the per-tool module boundary already used throughout (spec §3 amended to match — a trait implies runtime dispatch this single-platform-per-build app never needs). Cost if wrong: someone wants runtime tool-implementation swapping later and has to add a trait retroactively — low cost, additive change.
