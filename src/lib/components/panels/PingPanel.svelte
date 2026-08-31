<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { updatePanelStatus } from "../../stores/panels";

  interface PingReply {
    seq: number;
    ttl: number | null;
    time_ms: number | null;
  }

  interface PingSummary {
    transmitted: number;
    received: number;
    loss_pct: number;
    min_ms: number | null;
    avg_ms: number | null;
    max_ms: number | null;
  }

  let { panelId, target }: { panelId: string; target: string } = $props();

  let replies = $state<PingReply[]>([]);
  let summary = $state<PingSummary | null>(null);
  let errorMessage = $state<string | null>(null);
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    unlisteners.push(
      await listen<PingReply>(`panel:${panelId}:reply`, (event) => {
        replies = [...replies, event.payload];
      }),
    );
    unlisteners.push(
      await listen<PingSummary>(`panel:${panelId}:done`, (event) => {
        summary = event.payload;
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
      await invoke("run_ping", { panelId, target });
    } catch (err) {
      errorMessage = String(err);
      updatePanelStatus(panelId, "error");
    }
  });

  onDestroy(() => {
    for (const unlisten of unlisteners) unlisten();
  });
</script>

<div class="flex flex-col gap-2 h-full">
  <div class="flex-1 overflow-auto space-y-0.5">
    {#each replies as reply (reply.seq)}
      <div class="text-foreground">
        seq={reply.seq} ttl={reply.ttl ?? "?"} time={reply.time_ms?.toFixed(2) ?? "?"}ms
      </div>
    {/each}
  </div>
  {#if summary}
    <div class="border-t border-border pt-2 text-xs text-muted">
      {summary.transmitted} sent, {summary.received} received,
      <span class={summary.loss_pct > 0 ? "text-destructive" : "text-accent"}>
        {summary.loss_pct}% loss
      </span>
      {#if summary.avg_ms !== null}
        · avg {summary.avg_ms.toFixed(2)}ms
      {/if}
    </div>
  {/if}
  {#if errorMessage}
    <div class="text-destructive text-xs">{errorMessage}</div>
  {/if}
</div>
