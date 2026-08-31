import { describe, it, expect, beforeEach, vi } from "vitest";
import { get } from "svelte/store";
import { recentTargets, addRecentTarget } from "./recentTargets";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue(undefined),
}));

describe("recentTargets store", () => {
  beforeEach(() => {
    recentTargets.set([]);
  });

  it("adds a target to the front of the list", () => {
    addRecentTarget("1.1.1.1");
    addRecentTarget("example.com");
    expect(get(recentTargets)).toEqual(["example.com", "1.1.1.1"]);
  });

  it("moves an existing target to the front instead of duplicating it", () => {
    addRecentTarget("1.1.1.1");
    addRecentTarget("example.com");
    addRecentTarget("1.1.1.1");
    expect(get(recentTargets)).toEqual(["1.1.1.1", "example.com"]);
  });

  it("caps the list at 20 entries", () => {
    for (let i = 0; i < 25; i++) {
      addRecentTarget(`host-${i}.example`);
    }
    expect(get(recentTargets)).toHaveLength(20);
    expect(get(recentTargets)[0]).toBe("host-24.example");
  });
});
