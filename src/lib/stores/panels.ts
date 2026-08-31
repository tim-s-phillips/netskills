import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import type { Panel, PanelStatus, ToolName } from "../types";

export const panels = writable<Panel[]>([]);

function newPanelId(): string {
  return crypto.randomUUID();
}

export function addPanel(
  tool: ToolName,
  target: string,
  params: Record<string, unknown>,
): string {
  const id = newPanelId();
  const panel: Panel = {
    id,
    tool,
    target,
    params,
    status: "running",
    createdAt: Date.now(),
  };
  panels.update((list) => [...list, panel]);
  return id;
}

export function removePanel(id: string): void {
  panels.update((list) => list.filter((p) => p.id !== id));
  void invoke("kill_panel_process", { panelId: id });
}

export function updatePanelStatus(id: string, status: PanelStatus): void {
  panels.update((list) =>
    list.map((p) => (p.id === id ? { ...p, status } : p)),
  );
}
