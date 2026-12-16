import { getAppInfo } from "./api/bridge";

function wireSettingsDialog(): void {
  const button = document.querySelector<HTMLButtonElement>("#settings-button");
  const modal = document.querySelector<HTMLDialogElement>("#settings-modal");
  const closeButton =
    document.querySelector<HTMLButtonElement>("#settings-close");

  if (!button || !modal) return;

  button.addEventListener("click", () => {
    if (typeof modal.showModal === "function") {
      if (!modal.open) modal.showModal();
    } else {
      modal.setAttribute("open", "");
    }
  });

  closeButton?.addEventListener("click", () => {
    if (typeof modal.close === "function") {
      modal.close();
    } else {
      modal.removeAttribute("open");
    }
  });
}

async function init(): Promise<void> {
  wireSettingsDialog();

  const versionEl = document.querySelector<HTMLElement>("[data-app-version]");
  if (versionEl) {
    const info = await getAppInfo();
    versionEl.textContent = `v${info.version}`;
  }
}

window.addEventListener("DOMContentLoaded", () => {
  void init();
});
