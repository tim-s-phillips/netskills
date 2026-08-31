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
