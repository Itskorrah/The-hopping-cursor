import React from "react";
import { createRoot } from "react-dom/client";
import "@fontsource/dm-sans/400.css";
import "@fontsource/dm-sans/500.css";
import "@fontsource/dm-sans/600.css";
import "@fontsource/dm-sans/700.css";
import App from "./App";
import { applyAppearance, readAppearance } from "./appearance";
import "./styles.css";
document.documentElement.dataset.native = String(
  "__TAURI_INTERNALS__" in window,
);
applyAppearance(readAppearance());
createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
