import js from "@eslint/js";
import globals from "globals";
import reactHooks from "eslint-plugin-react-hooks";
import reactRefresh from "eslint-plugin-react-refresh";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist", "src-tauri/target", "node_modules"] },
  {
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    files: ["**/*.{ts,tsx}"],
    languageOptions: {
      ecmaVersion: 2022,
      globals: globals.browser,
    },
    plugins: {
      "react-hooks": reactHooks,
      "react-refresh": reactRefresh,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      "react-refresh/only-export-components": ["warn", { allowConstantExport: true }],
      // The Tauri dialog plugin makes these async (they return a Promise, always truthy), so
      // `if (window.confirm(...))` never waits. Use confirmAction in src/services/dialogs.ts.
      "no-restricted-globals": [
        "error",
        { name: "confirm", message: "Use await confirmAction() from services/dialogs." },
        { name: "alert", message: "Use the dialog plugin's message()." },
        { name: "prompt", message: "Not supported in the app window." },
      ],
      "no-restricted-properties": [
        "error",
        {
          object: "window",
          property: "confirm",
          message: "Use await confirmAction() from services/dialogs.",
        },
        { object: "window", property: "alert", message: "Use the dialog plugin's message()." },
        { object: "window", property: "prompt", message: "Not supported in the app window." },
      ],
    },
  },
);
