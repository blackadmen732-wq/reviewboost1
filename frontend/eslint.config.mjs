import { defineConfig, globalIgnores } from "eslint/config";
import nextVitals from "eslint-config-next/core-web-vitals";
import nextTypeScript from "eslint-config-next/typescript";

export default defineConfig([
  ...nextVitals,
  ...nextTypeScript,
  globalIgnores([
    ".next/**",
    ".playwright-browsers/**",
    "coverage/**",
    "lib/api/generated/**",
    "lib/server/rust/generated/**",
    "node_modules/**",
    "playwright-report/**",
    "test-results/**",
  ]),
]);
