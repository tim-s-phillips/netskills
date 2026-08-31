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
