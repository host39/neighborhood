import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";
import { pluginPwa } from "#pwa";

export default defineConfig({
  plugins: [pluginReact(), pluginPwa({ serverPaths: ["/api", "/health", "/.well-known"] })],
  html: {
    title: "Neighborhood",
    favicon: "./public/favicon.ico",
    appIcon: { icons: [{ src: "./public/apple-touch-icon.png", size: 180 }] },
    meta: {
      viewport: "width=device-width, initial-scale=1, viewport-fit=cover",
      "theme-color-light": {
        name: "theme-color",
        content: "#ffffff",
        media: "(prefers-color-scheme: light)",
      },
      "theme-color-dark": {
        name: "theme-color",
        content: "#0f172a",
        media: "(prefers-color-scheme: dark)",
      },
    },
    tags: [
      { tag: "link", attrs: { rel: "icon", type: "image/svg+xml", href: "favicon.svg" } },
      { tag: "link", attrs: { rel: "manifest", href: "/manifest.webmanifest" } },
    ],
  },
  server: {
    port: 4000,
  },
  resolve: {
    alias: {
      "@wasm": path.join(import.meta.dirname, "wasm"),
      "@web": path.join(import.meta.dirname, "src"),
      "@contracts": path.join(import.meta.dirname, "../../packages/contracts/ts"),
    },
  },
});
