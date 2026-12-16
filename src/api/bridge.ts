import { invoke } from "@tauri-apps/api/core";

export interface AppInfo {
  name: string;
  version: string;
}

const FALLBACK_APP_INFO: AppInfo = { name: "TV Movie Spin", version: "0.1.0" };

/**
 * Typed bridge over Tauri `invoke()` (doc 02: frontend never calls TMDB or
 * the filesystem directly). Falls back to static metadata when running in a
 * plain browser (Vite-only dev), where the Tauri bridge is unavailable.
 */
export async function getAppInfo(): Promise<AppInfo> {
  try {
    return await invoke<AppInfo>("app_info");
  } catch {
    return FALLBACK_APP_INFO;
  }
}

export interface TokenStatus {
  has_token: boolean;
}

/** Whether a TMDB token is saved. Never returns the token itself (doc 06). */
export async function getTokenStatus(): Promise<TokenStatus> {
  try {
    return await invoke<TokenStatus>("get_token_status");
  } catch {
    return { has_token: false };
  }
}

/**
 * Validate + persist a user-pasted TMDB token (Rust-side only).
 * Throws the Rust-provided user-facing message on failure; messages
 * never contain the token.
 */
export async function setTmdbToken(token: string): Promise<TokenStatus> {
  return invoke<TokenStatus>("set_tmdb_token", { token });
}

export interface DrawRequest {
  format: "movie" | "tv" | "both";
  era: string;
  without_genres: number[];
  runtime_cap: "any" | "under2h";
}

export interface DrawnTitle {
  tmdb_id: number;
  media_type: "movie" | "tv";
  title: string;
  release_year: number | null;
  vote_average: number;
  vote_count: number;
  runtime_or_seasons: string | null;
  runtime_minutes: number | null;
  number_of_seasons: number | null;
  genre_ids: number[];
  overview: string | null;
  poster_path: string | null;
  us_providers: string[];
  cached_at: string | null;
}

export interface DrawOutcome {
  titles: DrawnTitle[];
  expanded_pool: boolean;
}

/** Draw up to 3 gated titles for the current filter/banish selection. */
export async function drawTitles(request: DrawRequest): Promise<DrawOutcome> {
  return invoke<DrawOutcome>("draw_titles", { request });
}
