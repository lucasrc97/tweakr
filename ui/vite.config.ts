import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import pkg from "./package.json" with { type: "json" };

// Tauri expects a fixed port and the terminal must not be cleared (Rust errors show there).
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  define: { __APP_VERSION__: JSON.stringify(pkg.version) },
  server: { port: 1420, strictPort: true },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    target: "chrome120",
    outDir: "dist",
    emptyOutDir: true,
    // two pages: the main window and the on-screen notice window
    rollupOptions: { input: { main: "index.html", osd: "osd.html" } },
  },
});
