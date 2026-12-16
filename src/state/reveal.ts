/**
 * Flip / mulligan / commit state machine (doc 05 step 4).
 *
 * Rules: flip one card → either commit (Watch/Save/Veto, locks the
 * draw) or spend the single Mulligan (first card becomes dead and
 * unchoosable, flip a second card) → second reveal must commit.
 */

export type HistoryStatus = "watched" | "vetoed" | "saved";

export interface FlipState {
  /** Key of the currently revealed (choosable) card, if any. */
  revealedKey: string | null;
  /** Mulliganed first card(s): shown but never choosable/flippable again. */
  deadKeys: ReadonlySet<string>;
  mulliganUsed: boolean;
  locked: boolean;
  chosenKey: string | null;
  chosenStatus: HistoryStatus | null;
}

export function clueKey(mediaType: string, tmdbId: number): string {
  return `${mediaType}:${tmdbId}`;
}

export function createFlipState(): FlipState {
  return {
    revealedKey: null,
    deadKeys: new Set<string>(),
    mulliganUsed: false,
    locked: false,
    chosenKey: null,
    chosenStatus: null,
  };
}

export function canFlipCard(state: FlipState, key: string): boolean {
  if (state.locked || state.deadKeys.has(key) || state.revealedKey === key) {
    return false;
  }
  // Any face-up reveal blocks other flips. The mulligan flow clears
  // `revealedKey` (and kills that card), which is what re-enables
  // flipping exactly one more card — never a third.
  return state.revealedKey === null;
}

export function canMulligan(state: FlipState): boolean {
  return state.revealedKey !== null && !state.mulliganUsed && !state.locked;
}

export function flipCard(state: FlipState, key: string): FlipState {
  if (!canFlipCard(state, key)) return state;
  return { ...state, revealedKey: key };
}

export function useMulligan(state: FlipState): FlipState {
  if (!canMulligan(state) || state.revealedKey === null) return state;
  const deadKeys = new Set(state.deadKeys);
  deadKeys.add(state.revealedKey);
  return {
    ...state,
    deadKeys,
    revealedKey: null,
    mulliganUsed: true,
  };
}

export function chooseFlip(state: FlipState, status: HistoryStatus): FlipState {
  if (state.revealedKey === null || state.locked) return state;
  return {
    ...state,
    locked: true,
    chosenKey: state.revealedKey,
    chosenStatus: status,
  };
}
