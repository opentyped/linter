import hooks from "eslint-plugin-react-hooks";
import { defineConfig } from "eslint/config";
import { configs } from "typescript-eslint";

export default defineConfig(
  // Written from Rust types: tsc still reads them.
  { ignores: ["src/model/map.ts", "src/model/report.ts"] },
  configs.strictTypeChecked,
  configs.stylisticTypeChecked,
  hooks.configs.flat["recommended-latest"],
  {
    languageOptions: { parserOptions: { projectService: true } },
    rules: {
      "@typescript-eslint/consistent-type-definitions": ["error", "type"],
      "@typescript-eslint/restrict-template-expressions": ["error", { allowNumber: true }],
      "max-depth": ["error", 3],
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 12],
    },
  },
);
