import {
  drawMystery,
  getAppInfo,
  getTokenStatus,
  setTmdbToken,
  type MysteryClue,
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
import { formatClueLines } from "./state/mystery";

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

/** Step 1 (Sprint 3): top controls + banish hand → Step 3 mystery draw (Sprint 4). */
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
  const mysterySection = mustQuery<HTMLElement>("#mystery-step");
  const mysteryHand = mustQuery<HTMLElement>("#mystery-hand");
  const mysteryStatus = mustQuery<HTMLElement>("#mystery-status");
  const mysteryError = mustQuery<HTMLElement>("#mystery-error");
  const mysteryExpanded = mustQuery<HTMLElement>("#mystery-expanded");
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
    mysterySection.hidden = true;
    banishSection.hidden = false;
  }

  function renderMysteryCards(cards: MysteryClue[]): void {
    mysteryHand.replaceChildren();
    cards.forEach((clue, i) => {
      const card = document.createElement("article");
      card.className = `mystery-card deal-${Math.min(i + 1, 3)}`;
      card.setAttribute(
        "aria-label",
        `Mystery card: ${formatClueLines(clue).join(", ")}`,
      );
      formatClueLines(clue).forEach((line, lineIndex) => {
        const span = document.createElement("span");
        span.className = lineIndex === 0 ? "clue-year" : "clue-line";
        span.textContent = line;
        card.appendChild(span);
      });
      mysteryHand.appendChild(card);
    });
  }

  async function confirmDraw(banished: ReadonlySet<string>): Promise<void> {
    const format = readFormat();
    banishSection.hidden = true;
    mysterySection.hidden = false;
    mysteryHand.replaceChildren();
    mysteryError.textContent = "";
    mysteryStatus.textContent = "Dealing three mystery cards…";
    mysteryExpanded.hidden = true;

    try {
      const outcome = await drawMystery({
        format,
        era: eraSelect.value,
        without_genres: genreIdsForBanished(format, banished),
        runtime_cap:
          format === "tv" ? "any" : (runtimeSelect.value as "any" | "under2h"),
      });
      mysteryExpanded.hidden = !outcome.expanded_pool;
      renderMysteryCards(outcome.cards);
      if (outcome.cards.length === 0) {
        mysteryStatus.textContent = "";
        mysteryError.textContent =
          "No titles matched those filters. Widen the era or start over with fewer banishes.";
      } else if (outcome.cards.length < 3) {
        mysteryStatus.textContent = `Only ${outcome.cards.length} title${outcome.cards.length === 1 ? "" : "s"} matched — widen the era or start over with fewer banishes.`;
      } else {
        mysteryStatus.textContent =
          "Pick by the clues — flipping arrives next sprint.";
      }
    } catch (error) {
      mysteryStatus.textContent = "";
      mysteryError.textContent = errorText(error);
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
