import {
  drawMystery,
  getAppInfo,
  getTokenStatus,
  openTrailer,
  recordHistory,
  revealTitle,
  setTmdbToken,
  type MysteryClue,
  type RevealOutcome,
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
import { formatClueLines, genreNamesForClue } from "./state/mystery";
import {
  dealWildcards,
  togglePlayed,
  type ModifierId,
  type WildcardDef,
} from "./state/wildcards";
import {
  canFlipCard,
  canMulligan,
  chooseFlip,
  clueKey,
  createFlipState,
  flipCard,
  useMulligan,
  type FlipState,
  type HistoryStatus,
} from "./state/reveal";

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
  const wildcardSection = mustQuery<HTMLElement>("#wildcard-step");
  const wildcardHand = mustQuery<HTMLElement>("#wildcard-hand");
  const wildcardStatus = mustQuery<HTMLElement>("#wildcard-status");
  const wildcardConfirm = mustQuery<HTMLButtonElement>("#wildcard-confirm");
  const mysterySection = mustQuery<HTMLElement>("#mystery-step");
  const mysteryHand = mustQuery<HTMLElement>("#mystery-hand");
  const mysteryStatus = mustQuery<HTMLElement>("#mystery-status");
  const mysteryError = mustQuery<HTMLElement>("#mystery-error");
  const mysteryExpanded = mustQuery<HTMLElement>("#mystery-expanded");
  const mysteryOffline = mustQuery<HTMLElement>("#mystery-offline");
  const restartBtn = mustQuery<HTMLButtonElement>("#restart-button");
  const revealPanel = mustQuery<HTMLElement>("#reveal-panel");
  const revealPoster = mustQuery<HTMLImageElement>("#reveal-poster");
  const revealPosterPlaceholder = mustQuery<HTMLElement>(
    "#reveal-poster-placeholder",
  );
  const revealTitleEl = mustQuery<HTMLElement>("#reveal-title");
  const revealMeta = mustQuery<HTMLElement>("#reveal-meta");
  const revealHook = mustQuery<HTMLElement>("#reveal-hook");
  const revealProviders = mustQuery<HTMLElement>("#reveal-providers");
  const revealTrailerBtn = mustQuery<HTMLButtonElement>("#reveal-trailer");
  const revealStatus = mustQuery<HTMLElement>("#reveal-status");
  const watchBtn = mustQuery<HTMLButtonElement>("#action-watch");
  const saveBtn = mustQuery<HTMLButtonElement>("#action-save");
  const vetoBtn = mustQuery<HTMLButtonElement>("#action-veto");
  const mulliganBtn = mustQuery<HTMLButtonElement>("#action-mulligan");

  let selected = new Set<string>();
  let pendingBanished = new Set<string>();
  let playedModifier: ModifierId | null = null;
  let flipState: FlipState = createFlipState();
  let currentReveal: RevealOutcome | null = null;
  let cardEls = new Map<
    string,
    {
      btn: HTMLButtonElement;
      img: HTMLImageElement;
      placeholder: HTMLElement;
      backTitle: HTMLElement;
    }
  >();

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
    pendingBanished = new Set<string>();
    playedModifier = null;
    flipState = createFlipState();
    currentReveal = null;
    revealPanel.hidden = true;
    buildHand(dealBanishHand(readFormat()));
    refreshSelectionUi();
    wildcardSection.hidden = true;
    mysterySection.hidden = true;
    banishSection.hidden = false;
  }

  function updateWildcardUi(): void {
    const def = [
      ...wildcardHand.querySelectorAll<HTMLButtonElement>(".wildcard-card"),
    ];
    for (const btn of def) {
      const played = btn.dataset.modifierId === playedModifier;
      btn.classList.toggle("played", played);
      btn.setAttribute("aria-pressed", String(played));
      const stateEl = btn.querySelector<HTMLElement>(".wildcard-state");
      if (stateEl) stateEl.textContent = played ? "Played" : "Tap to play";
    }
    if (playedModifier) {
      const label =
        wildcardHand
          .querySelector<HTMLButtonElement>(".wildcard-card.played")
          ?.querySelector(".wildcard-label")?.textContent ?? playedModifier;
      wildcardStatus.textContent = `Played: ${label} — tap it again to unplay.`;
    } else {
      wildcardStatus.textContent = "Deal 2, play 0–1. Tap a card to play it.";
    }
  }

  function enterWildcardStep(banished: ReadonlySet<string>): void {
    pendingBanished = new Set(banished);
    playedModifier = null;
    banishSection.hidden = true;
    mysterySection.hidden = true;
    wildcardSection.hidden = false;

    const hand: WildcardDef[] = dealWildcards(readFormat());
    wildcardHand.replaceChildren();
    for (const card of hand) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "wildcard-card";
      btn.dataset.modifierId = card.id;
      btn.setAttribute("aria-pressed", "false");
      btn.setAttribute("aria-label", `${card.label}: ${card.blurb}`);

      const label = document.createElement("span");
      label.className = "wildcard-label";
      label.textContent = card.label;
      const blurb = document.createElement("span");
      blurb.className = "wildcard-blurb";
      blurb.textContent = card.blurb;
      const state = document.createElement("span");
      state.className = "wildcard-state";
      state.textContent = "Tap to play";
      btn.append(label, blurb, state);

      btn.addEventListener("click", () => {
        playedModifier = togglePlayed(playedModifier, card.id);
        updateWildcardUi();
      });
      wildcardHand.appendChild(btn);
    }
    updateWildcardUi();
    wildcardHand.querySelector<HTMLButtonElement>(".wildcard-card")?.focus();
  }

  function refreshCardButtons(): void {
    for (const [key, refs] of cardEls) {
      refs.btn.disabled = !canFlipCard(flipState, key);
    }
  }

  function updateRevealActions(): void {
    const locked = flipState.locked;
    watchBtn.disabled = locked || !currentReveal;
    saveBtn.disabled = locked || !currentReveal;
    vetoBtn.disabled = locked || !currentReveal;
    mulliganBtn.hidden = !canMulligan(flipState);
    mulliganBtn.disabled = locked || !currentReveal;
  }

  function renderRevealPanel(r: RevealOutcome): void {
    revealPanel.hidden = false;
    revealTitleEl.textContent = r.title;
    const genres = genreNamesForClue(r.media_type, r.genre_ids);
    const metaParts = [
      r.release_year !== null ? String(r.release_year) : null,
      genres.length > 0 ? genres.join(" • ") : null,
      `Rating ${r.vote_average.toFixed(1)}`,
      r.runtime_or_seasons,
    ].filter((p): p is string => p !== null);
    revealMeta.textContent = metaParts.join(" · ");
    revealHook.textContent = r.hook ?? "No synopsis available.";
    if (r.poster_data_url) {
      revealPoster.src = r.poster_data_url;
      revealPoster.alt = `${r.title} poster`;
      revealPoster.hidden = false;
      revealPosterPlaceholder.hidden = true;
    } else {
      revealPoster.hidden = true;
      revealPosterPlaceholder.hidden = false;
    }
    revealProviders.replaceChildren();
    if (r.us_providers.length === 0) {
      const badge = document.createElement("span");
      badge.className = "provider-badge";
      badge.textContent = "No US subscription streaming listed";
      revealProviders.appendChild(badge);
    } else {
      for (const name of r.us_providers) {
        const badge = document.createElement("span");
        badge.className = "provider-badge";
        badge.textContent = name;
        revealProviders.appendChild(badge);
      }
    }
    revealTrailerBtn.hidden = !r.trailer_url;
    revealTrailerBtn.dataset.url = r.trailer_url ?? "";
    revealStatus.textContent = "";
    updateRevealActions();
  }

  async function onFlipCard(
    key: string,
    clue: MysteryClue,
    refs: {
      img: HTMLImageElement;
      placeholder: HTMLElement;
      backTitle: HTMLElement;
    },
  ): Promise<void> {
    if (!canFlipCard(flipState, key)) return;
    mysteryError.textContent = "";
    mysteryStatus.textContent = "Revealing…";
    try {
      const reveal = await revealTitle(clue.tmdb_id, clue.media_type);
      flipState = flipCard(flipState, key);
      currentReveal = reveal;
      const btn = cardEls.get(key)?.btn;
      btn?.classList.add("revealed");
      if (reveal.poster_data_url) {
        refs.img.src = reveal.poster_data_url;
        refs.img.hidden = false;
        refs.placeholder.hidden = true;
      } else {
        refs.img.hidden = true;
        refs.placeholder.hidden = false;
      }
      refs.backTitle.textContent = reveal.title;
      mysteryStatus.textContent = "";
      renderRevealPanel(reveal);
      revealTitleEl.focus();
      refreshCardButtons();
    } catch (error) {
      mysteryStatus.textContent = "";
      mysteryError.textContent = errorText(error);
    }
  }

  function onMulligan(): void {
    if (!canMulligan(flipState) || flipState.revealedKey === null) return;
    const deadKey = flipState.revealedKey;
    flipState = useMulligan(flipState);
    currentReveal = null;
    const refs = cardEls.get(deadKey);
    refs?.btn.classList.add("dead");
    revealPanel.hidden = true;
    mysteryStatus.textContent =
      "Mulligan used — flip another card. This one is locked out.";
    refreshCardButtons();
    for (const [key, entry] of cardEls) {
      if (canFlipCard(flipState, key)) {
        entry.btn.focus();
        break;
      }
    }
  }

  async function onChoose(status: HistoryStatus): Promise<void> {
    if (!currentReveal || flipState.locked) return;
    const reveal = currentReveal;
    try {
      await recordHistory(reveal.tmdb_id, reveal.media_type, status);
    } catch (error) {
      revealStatus.textContent = errorText(error);
      return;
    }
    flipState = chooseFlip(flipState, status);
    const verb =
      status === "watched"
        ? "Locked in — enjoy the watch!"
        : status === "saved"
          ? "Saved for later."
          : "Vetoed — we'll never deal this again.";
    revealStatus.textContent = `${verb} (${reveal.title})`;
    refreshCardButtons();
    updateRevealActions();
  }

  function renderMysteryCards(cards: MysteryClue[]): void {
    mysteryHand.replaceChildren();
    cardEls = new Map();
    flipState = createFlipState();
    currentReveal = null;
    revealPanel.hidden = true;
    cards.forEach((clue, i) => {
      const key = clueKey(clue.media_type, clue.tmdb_id);
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `mystery-card deal-${Math.min(i + 1, 3)}`;
      btn.setAttribute(
        "aria-label",
        `Mystery card: ${formatClueLines(clue).join(", ")}`,
      );

      const inner = document.createElement("span");
      inner.className = "card-inner";

      const front = document.createElement("span");
      front.className = "card-face card-front";
      formatClueLines(clue).forEach((line, lineIndex) => {
        const span = document.createElement("span");
        span.className = lineIndex === 0 ? "clue-year" : "clue-line";
        span.textContent = line;
        front.appendChild(span);
      });

      const back = document.createElement("span");
      back.className = "card-face card-back";
      const img = document.createElement("img");
      img.className = "poster-thumb";
      img.alt = "";
      img.hidden = true;
      const placeholder = document.createElement("span");
      placeholder.className = "poster-placeholder";
      placeholder.textContent = "Poster unavailable";
      placeholder.hidden = true;
      const backTitle = document.createElement("span");
      backTitle.className = "revealed-title";
      back.append(img, placeholder, backTitle);

      inner.append(front, back);
      btn.appendChild(inner);
      const refs = { img, placeholder, backTitle };
      btn.addEventListener("click", () => {
        void onFlipCard(key, clue, refs);
      });
      cardEls.set(key, { btn, ...refs });
      mysteryHand.appendChild(btn);
    });
    refreshCardButtons();
  }

  async function confirmDraw(
    banished: ReadonlySet<string>,
    modifier: ModifierId | null,
  ): Promise<void> {
    const format = readFormat();
    banishSection.hidden = true;
    wildcardSection.hidden = true;
    mysterySection.hidden = false;
    mysteryHand.replaceChildren();
    mysteryError.textContent = "";
    mysteryStatus.textContent = "Dealing three mystery cards…";
    mysteryExpanded.hidden = true;
    mysteryOffline.hidden = true;

    try {
      const outcome = await drawMystery({
        format,
        era: eraSelect.value,
        without_genres: genreIdsForBanished(format, banished),
        runtime_cap:
          format === "tv" ? "any" : (runtimeSelect.value as "any" | "under2h"),
        modifier,
      });
      mysteryExpanded.hidden = !outcome.expanded_pool;
      mysteryOffline.hidden = !outcome.from_cache;
      renderMysteryCards(outcome.cards);
      if (outcome.cards.length > 0) {
        mysteryHand
          .querySelector<HTMLButtonElement>(".mystery-card:not(:disabled)")
          ?.focus();
      }
      if (outcome.cards.length === 0) {
        mysteryStatus.textContent = "";
        mysteryError.textContent =
          "No titles matched those filters. Widen the era or start over with fewer banishes.";
      } else if (outcome.cards.length < 3) {
        mysteryStatus.textContent = `Only ${outcome.cards.length} title${outcome.cards.length === 1 ? "" : "s"} matched — widen the era or start over with fewer banishes.`;
      } else {
        mysteryStatus.textContent = "Flip a card to reveal your pick.";
      }
    } catch (error) {
      mysteryStatus.textContent = "";
      mysteryError.textContent = errorText(error);
    }
  }

  watchBtn.addEventListener("click", () => {
    void onChoose("watched");
  });
  saveBtn.addEventListener("click", () => {
    void onChoose("saved");
  });
  vetoBtn.addEventListener("click", () => {
    void onChoose("vetoed");
  });
  mulliganBtn.addEventListener("click", onMulligan);
  revealTrailerBtn.addEventListener("click", () => {
    const url = revealTrailerBtn.dataset.url ?? "";
    if (!url) return;
    void openTrailer(url).catch((error: unknown) => {
      revealStatus.textContent = errorText(error);
    });
  });

  confirmBtn.addEventListener("click", () => {
    enterWildcardStep(new Set(selected));
  });
  skipBtn.addEventListener("click", () => {
    enterWildcardStep(new Set<string>());
  });
  wildcardConfirm.addEventListener("click", () => {
    void confirmDraw(new Set(pendingBanished), playedModifier);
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
