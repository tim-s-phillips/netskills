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
