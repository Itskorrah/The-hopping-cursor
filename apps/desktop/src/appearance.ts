export const appearances = ["system", "light", "dark"] as const;
export type Appearance = (typeof appearances)[number];

const appearanceKey = "hopping-cursor-appearance";
const systemAppearance = window.matchMedia("(prefers-color-scheme: dark)");

export function readAppearance(): Appearance {
  try {
    const value = localStorage.getItem(appearanceKey);
    if (value === "light" || value === "dark") return value;
  } catch {
    // The OS appearance still works when the webview cannot read storage.
  }
  return "system";
}

export function applyAppearance(value: Appearance) {
  document.documentElement.dataset.appearance = value;
  document.documentElement.dataset.theme =
    value === "system" ? (systemAppearance.matches ? "dark" : "light") : value;
}

export function saveAppearance(value: Appearance) {
  applyAppearance(value);
  try {
    localStorage.setItem(appearanceKey, value);
  } catch {
    // Keep the user's choice for this window even if storage is unavailable.
  }
}

systemAppearance.addEventListener("change", () => {
  if (document.documentElement.dataset.appearance === "system")
    applyAppearance("system");
});
