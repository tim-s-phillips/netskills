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

    // The command can reject before ever emitting a `panel:{id}:error` event
    // (e.g. spawn failure), so catch it here too rather than leaving the panel
    // stuck on "running" with an unhandled rejection.
    try {
      await invoke("run_traceroute", { panelId, target });
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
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
