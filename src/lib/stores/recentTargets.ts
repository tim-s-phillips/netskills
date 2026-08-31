import { writable, get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

const MAX_RECENT = 20;

export const recentTargets = writable<string[]>([]);

export async function loadRecentTargets(): Promise<void> {
  const loaded = await invoke<string[]>("load_recent_targets");
  recentTargets.set(loaded);
}

export function addRecentTarget(target: string): void {
  recentTargets.update((list) => {
    const withoutDup = list.filter((t) => t !== target);
    return [target, ...withoutDup].slice(0, MAX_RECENT);
  });
  void invoke("save_recent_targets", { targets: get(recentTargets) });
}
