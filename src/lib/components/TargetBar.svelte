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
