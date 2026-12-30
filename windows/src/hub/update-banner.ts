// The band at the top of the Coucou window when GitHub has a newer version
// (src-tauri/src/update.rs checks at launch): "Update now" or the release
// page, and × to hide it for that version.

import { h, clear } from "../views/dom";
import { t, onLanguageChange } from "../i18n/i18n";
import { Bridge, onEvent } from "../core/bridge";
import { NO_UPDATE, bannerVersion, isBusy, percent, type UpdateStatus } from "../core/update";

const DISMISSED = "hub.update.dismissed";

export function updateBanner(): HTMLElement {
  const el = h("div", { class: "hub-update", style: "display:none", role: "status" });
  let status: UpdateStatus = NO_UPDATE;
  let dismissed: string | null = null;
  try { dismissed = localStorage.getItem(DISMISSED); } catch { /* private mode */ }

  function draw() {
    const version = bannerVersion(status, dismissed);
    el.style.display = version ? "" : "none";
    clear(el);
    if (!version) return;
    const phase = status.phase;
    const line = phase.kind === "downloading" ? t("Downloading from GitHub… {percent} %", { percent: percent(phase.fraction) })
      : phase.kind === "verifying" ? t("Checking the download…")
        : phase.kind === "installing" ? t("Installing… Coucou closes and comes back by itself.")
          : phase.kind === "error" ? phase.message
            : t("You have {current} and GitHub has {published}.", { current: status.current, published: version });
    const text = h("div", { class: "hub-update-text" },
      h("strong", { text: t("Coucou {version} is out", { version }) }),
      h("span", { text: line }),
    );
    const actions: HTMLElement[] = [];
    if (!isBusy(phase)) {
      actions.push(status.canInstall
        ? h("button", { class: "hub-btn primary", text: t("Update now"), onclick: () => void Bridge.updateInstall() })
        : h("button", { class: "hub-btn primary", text: t("Get it on GitHub"), onclick: () => void Bridge.updateOpenPage() }));
      actions.push(h("button", {
        class: "hub-update-x",
        title: t("Close"),
        "aria-label": t("Close"),
        text: "×",
        onclick: () => {
          dismissed = version;
          try { localStorage.setItem(DISMISSED, version); } catch { /* private mode */ }
          draw();
        },
      }));
    }
    el.append(text, ...actions);
  }

  void onEvent<UpdateStatus>("update-status", (fresh) => { status = fresh; draw(); });
  void Bridge.updateStatus().then((fresh) => { if (fresh) { status = fresh; draw(); } });
  onLanguageChange(draw);
  return el;
}
