import {
  drawTitles,
  getAppInfo,
  getTokenStatus,
  setTmdbToken,
} from "./api/bridge";

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

async function refreshTokenStatus(): Promise<void> {
  const statusEl = document.querySelector<HTMLElement>("#token-status");
  if (!statusEl) return;
  const status = await getTokenStatus();
  statusEl.textContent = status.has_token
    ? "A TMDB token is saved on this computer."
    : "No TMDB token saved yet.";
}

function wireSettingsDialog(): void {
  const button = document.querySelector<HTMLButtonElement>("#settings-button");
  const modal = document.querySelector<HTMLDialogElement>("#settings-modal");
  const closeButton =
    document.querySelector<HTMLButtonElement>("#settings-close");
  const saveButton = document.querySelector<HTMLButtonElement>("#token-save");
  const tokenInput =
    document.querySelector<HTMLInputElement>("#tmdb-token-input");
  const feedback = document.querySelector<HTMLElement>("#token-feedback");

  if (!button || !modal) return;

  button.addEventListener("click", () => {
    void refreshTokenStatus();
    if (typeof modal.showModal === "function") {
      if (!modal.open) modal.showModal();
    } else {
      modal.setAttribute("open", "");
    }
  });

  closeButton?.addEventListener("click", () => {
    if (tokenInput) tokenInput.value = "";
    if (typeof modal.close === "function") {
      modal.close();
    } else {
      modal.removeAttribute("open");
    }
  });

  saveButton?.addEventListener("click", () => {
    void (async () => {
      const token = tokenInput?.value ?? "";
      if (feedback) feedback.textContent = "Validating with TMDB…";
      try {
        await setTmdbToken(token);
        // Never keep the token in the DOM after handing it to Rust (doc 06).
        if (tokenInput) tokenInput.value = "";
        if (feedback) feedback.textContent = "Token saved.";
        await refreshTokenStatus();
      } catch (error) {
        if (feedback) feedback.textContent = errorText(error);
      }
    })();
  });
}

/** Sprint 2 temporary verification affordance — replaced by the real loop in Sprint 3–4. */
function wireDebugDraw(): void {
  const button =
    document.querySelector<HTMLButtonElement>("#debug-draw-button");
  const output = document.querySelector<HTMLElement>("#debug-output");
  if (!button || !output) return;

  button.addEventListener("click", () => {
    void (async () => {
      output.textContent = "Drawing…";
      try {
        const outcome = await drawTitles({
          format: "both",
          era: "All",
          without_genres: [],
        });
        const lines = outcome.titles.map(
          (t) =>
            `${t.title} (${t.release_year ?? "?"}) · ${
              t.media_type === "movie" ? "Movie" : "TV"
            } · ${t.vote_average.toFixed(1)} (${t.vote_count} votes) · ${
              t.runtime_or_seasons ?? "runtime unknown"
            }`,
        );
        output.textContent =
          lines.join("\n") +
          `\n${outcome.expanded_pool ? "Expanded pool slightly to find 3 matches." : ""}`;
      } catch (error) {
        output.textContent = errorText(error);
      }
    })();
  });
}

async function init(): Promise<void> {
  wireSettingsDialog();
  wireDebugDraw();
  void refreshTokenStatus();

  const versionEl = document.querySelector<HTMLElement>("[data-app-version]");
  if (versionEl) {
    const info = await getAppInfo();
    versionEl.textContent = `v${info.version}`;
  }
}

window.addEventListener("DOMContentLoaded", () => {
  void init();
});
