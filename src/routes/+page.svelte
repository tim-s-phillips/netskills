<script lang="ts">
  import TargetBar from "../lib/components/TargetBar.svelte";
  import Workspace from "../lib/components/Workspace.svelte";
</script>

<main class="app-shell h-screen w-screen flex flex-col bg-background text-foreground">
  <TargetBar />
  <Workspace />
</main>
