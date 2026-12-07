// ESLint flat config of the Studio: typescript-eslint strict-type-checked plus a few size and safety rules.
// `npm run lint` checks src, as CI does (the studio-web job); the tests are covered by this config but not held to it
// (`node lint/node_modules/eslint/bin/eslint.js tests`).
// typescript-eslint does not support TypeScript 7 yet, so ESLint, typescript-eslint and TypeScript 6 live in their own
// package, lint/ (installed by `npm run lint:install`), and are loaded from there.
import { createRequire } from "node:module";

const require = createRequire(new URL("./lint/package.json", import.meta.url));
const tseslint = require("typescript-eslint");

export default tseslint.config(
  {
    ignores: ["dist/**", "out/**", "node_modules/**", "lint/**", "test-results*/**", "playwright-report/**", "**/*.mjs", "**/*.js", "vite.config.ts"],
  },
  {
    files: ["src/**/*.{ts,tsx}", "tests/**/*.ts", "playwright.config.ts"],
    extends: [...tseslint.configs.strictTypeChecked],
    languageOptions: {
      parserOptions: {
        project: ["./tsconfig.json", "./tsconfig.node.json", "./tsconfig.test.json"],
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      "@typescript-eslint/switch-exhaustiveness-check": ["error", { considerDefaultExhaustiveForUnions: true }],
      "@typescript-eslint/no-non-null-assertion": "error",
      "@typescript-eslint/consistent-type-assertions": ["error", { assertionStyle: "never" }],
      "@typescript-eslint/no-unnecessary-condition": "error",
      "@typescript-eslint/prefer-readonly": "error",
      // a number in a template is its decimal text; `() => setX(v)` is the arrow shorthand of React handlers
      "@typescript-eslint/restrict-template-expressions": ["error", { allowNumber: true }],
      "@typescript-eslint/no-confusing-void-expression": ["error", { ignoreArrowShorthand: true }],
      "@typescript-eslint/no-unused-vars": ["error", { ignoreRestSiblings: true }],
      complexity: ["error", 15],
      "max-depth": ["error", 4],
      "max-lines-per-function": ["error", 80],
    },
  },
);
