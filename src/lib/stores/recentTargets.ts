import { writable } from "svelte/store";

const MAX_RECENT = 20;

export const recentTargets = writable<string[]>([]);

export function addRecentTarget(target: string): void {
  recentTargets.update((list) => {
    const withoutDup = list.filter((t) => t !== target);
    return [target, ...withoutDup].slice(0, MAX_RECENT);
  });
}
