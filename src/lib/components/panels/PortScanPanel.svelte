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
