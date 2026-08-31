import { describe, it, expect, beforeEach, vi } from "vitest";
import { get } from "svelte/store";
import { panels, addPanel, removePanel, updatePanelStatus } from "./panels";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue(undefined),
}));

describe("panels store", () => {
  beforeEach(() => {
    panels.set([]);
  });

  it("addPanel adds a running panel and returns its id", () => {
    const id = addPanel("ping", "1.1.1.1", {});
    const list = get(panels);
    expect(list).toHaveLength(1);
    expect(list[0]).toMatchObject({
      id,
      tool: "ping",
      target: "1.1.1.1",
      status: "running",
    });
  });

  it("removePanel removes the panel by id", () => {
    const id = addPanel("dns", "example.com", {});
    removePanel(id);
    expect(get(panels)).toHaveLength(0);
  });

  it("updatePanelStatus changes only the targeted panel's status", () => {
    const id1 = addPanel("ping", "1.1.1.1", {});
    const id2 = addPanel("whois", "example.com", {});
    updatePanelStatus(id1, "done");
    const list = get(panels);
    expect(list.find((p) => p.id === id1)?.status).toBe("done");
    expect(list.find((p) => p.id === id2)?.status).toBe("running");
  });
});
