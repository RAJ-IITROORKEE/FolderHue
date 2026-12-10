import { StrictMode, useEffect } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { reportUiReady } from "./ipc";
import "./app.css";

/**
 * Signals the backend once the first render is committed and interactive.
 * An effect is used instead of requestAnimationFrame because animation frames
 * stall while the window is covered, which would distort startup measurements.
 */
function ReadySignal() {
  useEffect(() => {
    reportUiReady().catch(() => undefined);
  }, []);
  return null;
}

const rootElement = document.getElementById("root");
if (rootElement === null) {
  throw new Error("Missing #root element");
}

createRoot(rootElement).render(
  <StrictMode>
    <App />
    <ReadySignal />
  </StrictMode>,
);
