import process from "node:process";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig, type UserConfig } from "vite";

const host: string | undefined = process.env.TAURI_DEV_HOST;

// Port and watch settings follow https://v2.tauri.app/start/frontend/sveltekit/
export default defineConfig(
  (): UserConfig => ({
    plugins: [sveltekit()],
    clearScreen: false,
    server: {
      port: 1420,
      strictPort: true,
      host: host || "127.0.0.1",
      hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
      watch: { ignored: ["**/src-tauri/**"] },
    },
  }),
);
