import {
  drawTitles,
  getAppInfo,
  getTokenStatus,
  setTmdbToken,
  type DrawnTitle,
} from "./api/bridge";
import {
  canConfirmBanish,
  dealBanishHand,
  genreIdsForBanished,
  isRuntimeCapDisabled,
  toggleBanished,
  type FormatFilter,
  type GenreCardDef,
} from "./state/genres";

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

function formatPoolLine(t: DrawnTitle): string {
  const media = t.media_type === "movie" ? "Movie" : "TV";
  const year = t.release_year ?? "?";
  const runtime = t.runtime_or_seasons ?? "runtime unknown";
  return `${t.title} (${year}) · ${media} · Rating ${t.vote_average.toFixed(1)} (${t.vote_count} votes) · ${runtime}`;
}

/** Step 1 (Sprint 3): top controls + banish hand → draw → pool check. */
function mustQuery<T extends HTMLElement>(selector: string): T {
  const el = document.querySelector<T>(selector);
  if (!el) throw new Error(`Missing required element: ${selector}`);
  return el;
}

function wireGameLoop(): void {
  const formatSelect = mustQuery<HTMLSelectElement>("#format-select");
  const eraSelect = mustQuery<HTMLSelectElement>("#era-select");
  const runtimeSelect = mustQuery<HTMLSelectElement>("#runtime-select");
  const handEl = mustQuery<HTMLElement>("#banish-hand");
  const statusEl = mustQuery<HTMLElement>("#banish-status");
  const confirmBtn = mustQuery<HTMLButtonElement>("#banish-confirm");
  const skipBtn = mustQuery<HTMLButtonElement>("#banish-skip");
  const banishSection = mustQuery<HTMLElement>("#banish-step");
  const poolSection = mustQuery<HTMLElement>("#pool-check");
  const poolList = mustQuery<HTMLElement>("#pool-list");
  const poolError = mustQuery<HTMLElement>("#pool-error");
  const poolExpanded = mustQuery<HTMLElement>("#pool-expanded");
  const restartBtn = mustQuery<HTMLButtonElement>("#restart-button");

  let selected = new Set<string>();

  const readFormat = (): FormatFilter => formatSelect.value as FormatFilter;

  function applyRuntimeRule(): void {
    const disabled = isRuntimeCapDisabled(readFormat());
    runtimeSelect.disabled = disabled;
    if (disabled) runtimeSelect.value = "any";
  }

  function refreshSelectionUi(): void {
    confirmBtn.disabled = !canConfirmBanish(selected);
    statusEl.textContent =
      selected.size === 0
        ? "Select 2–3 cards to banish, or skip."
        : `${selected.size} banished — select 2–3 to banish, or skip.`;
  }

  function buildHand(hand: GenreCardDef[]): void {
    handEl.replaceChildren();
    for (const card of hand) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "genre-card";
      btn.dataset.cardId = card.id;
      btn.setAttribute("aria-pressed", "false");

      const label = document.createElement("span");
      label.textContent = card.label;
      const sub = document.createElement("span");
      sub.className = "genre-sub";
      sub.textContent = "Tap to banish";
      btn.append(label, sub);

      btn.addEventListener("click", () => {
        selected = toggleBanished(selected, card.id);
        const banished = selected.has(card.id);
        btn.classList.toggle("banished", banished);
        btn.setAttribute("aria-pressed", String(banished));
        sub.textContent = banished ? "Banished" : "Tap to banish";
        refreshSelectionUi();
      });

      handEl.appendChild(btn);
    }
  }

  function startBanishStep(): void {
    selected = new Set<string>();
    buildHand(dealBanishHand(readFormat()));
    refreshSelectionUi();
    poolSection.hidden = true;
    banishSection.hidden = false;
  }

  async function confirmDraw(banished: ReadonlySet<string>): Promise<void> {
    const format = readFormat();
    banishSection.hidden = true;
    poolSection.hidden = false;
    poolList.replaceChildren();
    poolError.textContent = "Drawing from the filtered pool…";
    poolExpanded.hidden = true;

    try {
      const outcome = await drawTitles({
        format,
        era: eraSelect.value,
        without_genres: genreIdsForBanished(format, banished),
        runtime_cap:
          format === "tv" ? "any" : (runtimeSelect.value as "any" | "under2h"),
      });
      poolExpanded.hidden = !outcome.expanded_pool;
      if (outcome.titles.length === 0) {
        poolError.textContent =
          "No titles matched those filters. Widen the era or banish fewer genres.";
        return;
      }
      poolError.textContent = "";
      for (const t of outcome.titles) {
        const li = document.createElement("li");
        li.textContent = formatPoolLine(t);
        poolList.appendChild(li);
      }
    } catch (error) {
      poolError.textContent = errorText(error);
    }
  }

  confirmBtn.addEventListener("click", () => {
    void confirmDraw(new Set(selected));
  });
  skipBtn.addEventListener("click", () => {
    void confirmDraw(new Set<string>());
  });
  restartBtn.addEventListener("click", () => {
    startBanishStep();
    handEl.querySelector<HTMLButtonElement>(".genre-card")?.focus();
  });

  for (const select of [formatSelect, eraSelect, runtimeSelect]) {
    select.addEventListener("change", () => {
      applyRuntimeRule();
      startBanishStep();
    });
  }

  applyRuntimeRule();
  startBanishStep();
}

async function init(): Promise<void> {
  wireSettingsDialog();
  wireGameLoop();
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
