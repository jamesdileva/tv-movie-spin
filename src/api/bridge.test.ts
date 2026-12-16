import { beforeEach, describe, expect, it, vi } from "vitest";

const { mockInvoke } = vi.hoisted(() => ({
  mockInvoke: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: mockInvoke,
}));

import { getAppInfo } from "./bridge";

describe("getAppInfo", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it("returns the Rust-reported app info when the bridge is available", async () => {
    mockInvoke.mockResolvedValueOnce({
      name: "TV Movie Spin",
      version: "9.9.9",
    });

    await expect(getAppInfo()).resolves.toEqual({
      name: "TV Movie Spin",
      version: "9.9.9",
    });
    expect(mockInvoke).toHaveBeenCalledWith("app_info");
  });

  it("falls back to static metadata when the Tauri bridge is unavailable", async () => {
    mockInvoke.mockRejectedValueOnce(new Error("no bridge"));

    await expect(getAppInfo()).resolves.toEqual({
      name: "TV Movie Spin",
      version: "0.1.0",
    });
  });
});
