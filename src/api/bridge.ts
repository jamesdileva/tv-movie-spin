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

/**
 * Clue-only card back (doc 05 step 3). Title/poster/overview are
 * deliberately absent — the mystery cannot be spoiled by the frontend.
 */
export interface MysteryClue {
  tmdb_id: number;
  media_type: "movie" | "tv";
  release_year: number | null;
  genre_ids: number[];
  vote_average: number;
  runtime_or_seasons: string | null;
}

export interface MysteryDrawOutcome {
  cards: MysteryClue[];
  expanded_pool: boolean;
}

/** Draw up to 3 face-down mystery cards for the current selection. */
export async function drawMystery(
  request: DrawRequest,
): Promise<MysteryDrawOutcome> {
  return invoke<MysteryDrawOutcome>("draw_mystery", { request });
}
