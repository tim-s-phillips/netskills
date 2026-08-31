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

  // Hides the dropdown only when focus actually leaves the input+list group, so a
  // keyboard user can Tab from the input into a suggestion and press Enter. A blind
  // timeout would tear the list down before they got there.
  function handleFocusOut(
    event: FocusEvent & { currentTarget: EventTarget & HTMLDivElement },
  ) {
    const next = event.relatedTarget;
    if (next instanceof Node && event.currentTarget.contains(next)) return;
    showSuggestions = false;
  }
</script>

<div class="target-bar flex items-center gap-3 border-b border-border bg-card px-4 py-3 relative">
  <div class="flex items-center gap-2 shrink-0" title="netskills">
    <svg viewBox="0 0 100 100" width="22" height="22" aria-hidden="true">
      <g stroke="#22C55E" stroke-width="5" stroke-linecap="round" opacity="0.55">
        <line x1="50" y1="50" x2="20" y2="26" />
        <line x1="50" y1="50" x2="80" y2="26" />
        <line x1="50" y1="50" x2="50" y2="82" />
      </g>
      <g fill="#22C55E">
        <circle cx="20" cy="26" r="9" />
        <circle cx="80" cy="26" r="9" />
        <circle cx="50" cy="82" r="9" />
      </g>
      <circle cx="50" cy="50" r="12" fill="#0F172A" stroke="#22C55E" stroke-width="4" />
      <circle cx="50" cy="50" r="5" fill="#22C55E" />
    </svg>
    <span class="font-sans font-semibold text-sm text-foreground tracking-wide hidden sm:inline">
      netskills
    </span>
  </div>

  <div class="relative flex-1 max-w-md" onfocusout={handleFocusOut}>
    <input
      class="w-full rounded bg-background border border-border px-3 py-1.5 font-mono text-sm text-foreground placeholder:text-muted focus:outline-none focus:ring-1 focus:ring-accent"
      type="text"
      placeholder="hostname or IP"
      bind:value={target}
      onfocus={() => (showSuggestions = true)}
    />

    {#if showSuggestions && $recentTargets.length > 0}
      <ul class="absolute top-full left-0 mt-1 w-full rounded border border-border bg-card shadow-lg z-10 font-mono text-sm">
        {#each $recentTargets as recent (recent)}
          <li>
            <button
              type="button"
              class="w-full text-left px-3 py-1.5 text-foreground hover:bg-background cursor-pointer focus:outline-none focus:bg-background focus:ring-1 focus:ring-accent"
              onmousedown={() => selectSuggestion(recent)}
              onclick={() => selectSuggestion(recent)}
            >
              {recent}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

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
