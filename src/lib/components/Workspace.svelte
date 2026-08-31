<script lang="ts">
  import { panels } from "../stores/panels";
  import PanelFrame from "./PanelFrame.svelte";
  import PingPanel from "./panels/PingPanel.svelte";
  import TraceroutePanel from "./panels/TraceroutePanel.svelte";
  import MtrPanel from "./panels/MtrPanel.svelte";
  import DnsPanel from "./panels/DnsPanel.svelte";
  import WhoisPanel from "./panels/WhoisPanel.svelte";
  import PortScanPanel from "./panels/PortScanPanel.svelte";
  import ArpPanel from "./panels/ArpPanel.svelte";
</script>

<div class="workspace flex-1 flex flex-wrap items-start gap-3 p-3 overflow-auto">
  {#if $panels.length === 0}
    <div class="w-full h-full flex items-center justify-center text-muted font-mono text-sm">
      Enter a target above and run a tool to open a panel.
    </div>
  {/if}
  {#each $panels as panel (panel.id)}
    <PanelFrame {panel}>
      {#if panel.tool === "ping"}
        <PingPanel panelId={panel.id} target={panel.target} />
      {:else if panel.tool === "traceroute"}
        <TraceroutePanel panelId={panel.id} target={panel.target} />
      {:else if panel.tool === "mtr"}
        <MtrPanel panelId={panel.id} target={panel.target} />
      {:else if panel.tool === "dns"}
        <DnsPanel panelId={panel.id} target={panel.target} />
      {:else if panel.tool === "whois"}
        <WhoisPanel panelId={panel.id} target={panel.target} />
      {:else if panel.tool === "portscan"}
        <PortScanPanel panelId={panel.id} target={panel.target} />
      {:else if panel.tool === "arp"}
        <ArpPanel panelId={panel.id} target={panel.target} />
      {:else}
        <span class="text-muted">
          {panel.tool} panel content — implemented per-tool in Phase 2
        </span>
      {/if}
    </PanelFrame>
  {/each}
</div>
