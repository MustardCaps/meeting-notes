import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { api } from "./services/api";
import {
  applyThemePrefs,
  DARK_THEME_SETTING,
  LIGHT_THEME_SETTING,
  MATCH_MAC_SETTING,
  prefsFromSettings,
  THEME_SETTING,
} from "./lib/theme";

// Excalidraw loads its fonts from this path. The fonts ship in public/fonts, so the app makes
// no network call for them.
(window as unknown as { EXCALIDRAW_ASSET_PATH: string }).EXCALIDRAW_ASSET_PATH = "/";
import "./index.css";

// The saved setting is the source of truth; index.html already showed the cached copy.
Promise.all(
  [THEME_SETTING, MATCH_MAC_SETTING, LIGHT_THEME_SETTING, DARK_THEME_SETTING].map((key) =>
    api.getSetting(key),
  ),
)
  .then(([theme, matchMac, light, dark]) =>
    applyThemePrefs(prefsFromSettings({ theme, matchMac, light, dark })),
  )
  .catch(() => undefined);

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
