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
