import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import path from "node:path";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    strictPort: true,
    port: 1420
  },
  resolve: {
    alias: {
      "@lumen/shared-types": path.resolve(__dirname, "../../packages/shared-types/src"),
      "@lumen/color-engine": path.resolve(__dirname, "../../packages/color-engine/src"),
      "@lumen/reactive-engine": path.resolve(__dirname, "../../packages/reactive-engine/src"),
      "@lumen/audio-engine": path.resolve(__dirname, "../../packages/audio-engine/src")
    }
  }
});
