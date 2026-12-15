import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

import { MAP, PROBLEMS } from "./src/model/repo.ts";

// `npm run dev` shows what `linter-view` serves on its own port.
export default defineConfig({
  plugins: [react()],
  server: { proxy: { [MAP]: "http://localhost:4600", [PROBLEMS]: "http://localhost:4600" } },
});
