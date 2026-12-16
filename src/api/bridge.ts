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
