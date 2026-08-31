<script lang="ts">
  import { onMount } from "svelte";
  import TargetBar from "../lib/components/TargetBar.svelte";
  import Workspace from "../lib/components/Workspace.svelte";
  import { loadRecentTargets } from "../lib/stores/recentTargets";

  onMount(() => {
    void loadRecentTargets();
  });
</script>

<main class="app-shell h-screen w-screen flex flex-col bg-background text-foreground">
  <TargetBar />
  <Workspace />
</main>
