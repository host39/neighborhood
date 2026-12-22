// How the app looks on this device.

import { useSyncExternalStore } from "react";
import { z } from "zod";

const themeSchema = z.enum(["light", "dark", "system"]).catch("system");

export type Theme = z.infer<typeof themeSchema>;

const KEY = "neighborhood.theme";
const listeners = new Set<() => void>();

const readTheme = () => themeSchema.parse(localStorage.getItem(KEY));

/** Hands the theme to the style sheet. */
export function applyTheme(): void {
  document.documentElement.dataset.theme = readTheme();
  for (const listener of listeners) {
    listener();
  }
}

export function changeTheme(theme: Theme): void {
  localStorage.setItem(KEY, theme);
  applyTheme();
}

window.addEventListener("storage", (event) => {
  if (event.key === KEY) {
    applyTheme();
  }
});

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useTheme(): Theme {
  return useSyncExternalStore(subscribe, readTheme);
}
