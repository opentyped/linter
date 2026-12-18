import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

import { MAP, PROBLEMS } from "./src/repo/read.ts";

// `npm run dev` asks `linter ui`, on its own port, for what the page reads.
export default defineConfig({
  plugins: [react()],
  server: { proxy: { [MAP]: "http://localhost:4600", [PROBLEMS]: "http://localhost:4600" } },
});
