import { beforeEach, describe, expect, it, vi } from "vitest";

const { mockInvoke } = vi.hoisted(() => ({
  mockInvoke: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: mockInvoke,
}));

import {
  drawMystery,
  getAppInfo,
  getTokenStatus,
  openTrailer,
  recordHistory,
  revealTitle,
  setTmdbToken,
} from "./bridge";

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

describe("token bridge", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it("reports saved-token status from Rust", async () => {
    mockInvoke.mockResolvedValueOnce({ has_token: true });
    await expect(getTokenStatus()).resolves.toEqual({ has_token: true });
    expect(mockInvoke).toHaveBeenCalledWith("get_token_status");
  });

  it("falls back to no-token when the bridge is unavailable", async () => {
    mockInvoke.mockRejectedValueOnce(new Error("no bridge"));
    await expect(getTokenStatus()).resolves.toEqual({ has_token: false });
  });

  it("sends the pasted token to Rust for validation + storage", async () => {
    mockInvoke.mockResolvedValueOnce({ has_token: true });
    await expect(setTmdbToken("abc")).resolves.toEqual({ has_token: true });
    expect(mockInvoke).toHaveBeenCalledWith("set_tmdb_token", { token: "abc" });
  });

  it("propagates Rust validation errors to the caller", async () => {
    mockInvoke.mockRejectedValueOnce("TMDB rejected this token.");
    await expect(setTmdbToken("bad")).rejects.toBe("TMDB rejected this token.");
  });
});

describe("drawMystery", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it("passes the draw request through to Rust", async () => {
    const outcome = { cards: [], expanded_pool: false, from_cache: true };
    mockInvoke.mockResolvedValueOnce(outcome);
    const request = {
      format: "both" as const,
      era: "2010s",
      without_genres: [27],
      runtime_cap: "any" as const,
      modifier: "critics-darling" as const,
    };
    await expect(drawMystery(request)).resolves.toEqual(outcome);
    expect(mockInvoke).toHaveBeenCalledWith("draw_mystery", { request });
  });
});

describe("reveal + history bridge", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it("requests a reveal by id + media type", async () => {
    mockInvoke.mockResolvedValueOnce({ title: "Inception" });
    await expect(revealTitle(27205, "movie")).resolves.toEqual({
      title: "Inception",
    });
    expect(mockInvoke).toHaveBeenCalledWith("reveal_title", {
      tmdbId: 27205,
      mediaType: "movie",
    });
  });

  it("records history choices and trailer opens", async () => {
    mockInvoke.mockResolvedValue(undefined);
    await recordHistory(95396, "tv", "watched");
    expect(mockInvoke).toHaveBeenCalledWith("record_history", {
      tmdbId: 95396,
      mediaType: "tv",
      status: "watched",
    });
    await openTrailer("https://www.youtube.com/watch?v=abc123");
    expect(mockInvoke).toHaveBeenCalledWith("open_external", {
      url: "https://www.youtube.com/watch?v=abc123",
    });
  });
});
