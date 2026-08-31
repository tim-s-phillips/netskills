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
  let errorMessage = $state<string | null>(null);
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

    unlisteners.push(
      await listen<string>(`panel:${panelId}:error`, (event) => {
        errorMessage = event.payload;
        updatePanelStatus(panelId, "error");
      }),
    );

    // The command can reject before ever emitting a `panel:{id}:error` event
    // (e.g. spawn failure), so catch it here too rather than leaving the panel
    // stuck on "running" with an unhandled rejection.
    try {
      await invoke("run_mtr", { panelId, target });
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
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
  {#if errorMessage}
    <div class="text-destructive text-xs mt-2">{errorMessage}</div>
  {/if}
</div>
