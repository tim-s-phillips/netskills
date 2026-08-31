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
