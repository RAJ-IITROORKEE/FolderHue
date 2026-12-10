import { useEffect, useRef, useState } from "react";

import { FolderPlaceholder } from "./FolderPlaceholder";
import {
  SCHEMA_VERSION,
  getAppInfo,
  normalizeRecipe,
  toIpcError,
  type StyleRecipe,
} from "./ipc";

const DEFAULT_PRIMARY_COLOR = "#10b981";
const DEFAULT_ACCENT_COLOR = "#047857";
const PLACEHOLDER_TEMPLATE_ID = "classic";
const MAX_COLOR_INPUT_LENGTH = 7;

export function App() {
  const [primaryColor, setPrimaryColor] = useState(DEFAULT_PRIMARY_COLOR);
  const [accentColor, setAccentColor] = useState(DEFAULT_ACCENT_COLOR);
  const [recipe, setRecipe] = useState<StyleRecipe | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [version, setVersion] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    let cancelled = false;
    getAppInfo()
      .then((info) => {
        if (!cancelled) {
          setVersion(info.version);
        }
      })
      .catch(() => {
        // The version label is cosmetic; the preview reports backend errors.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    // Newest request wins: a slow older response must not overwrite the preview.
    const requestId = latestRequestId.current + 1;
    latestRequestId.current = requestId;

    normalizeRecipe({
      schemaVersion: SCHEMA_VERSION,
      templateId: PLACEHOLDER_TEMPLATE_ID,
      primaryColor,
      accentColor,
    })
      .then((normalized) => {
        if (latestRequestId.current === requestId) {
          setRecipe(normalized);
          setErrorMessage(null);
        }
      })
      .catch((reason: unknown) => {
        if (latestRequestId.current === requestId) {
          setErrorMessage(toIpcError(reason).message);
        }
      });
  }, [primaryColor, accentColor]);

  return (
    <main className="app">
      <header className="app-header">
        <h1>FoldRune</h1>
        {version !== null && <span className="app-version">v{version}</span>}
      </header>

      <section className="preview" aria-label="Preview">
        {recipe !== null && (
          <FolderPlaceholder primaryColor={recipe.primaryColor} accentColor={recipe.accentColor} />
        )}
      </section>

      <form className="properties" aria-label="Folder colors" onSubmit={(event) => event.preventDefault()}>
        <label>
          Primary color
          <input
            type="text"
            value={primaryColor}
            maxLength={MAX_COLOR_INPUT_LENGTH}
            spellCheck={false}
            autoComplete="off"
            aria-invalid={errorMessage !== null}
            onChange={(event) => setPrimaryColor(event.target.value)}
          />
        </label>
        <label>
          Accent color
          <input
            type="text"
            value={accentColor}
            maxLength={MAX_COLOR_INPUT_LENGTH}
            spellCheck={false}
            autoComplete="off"
            aria-invalid={errorMessage !== null}
            onChange={(event) => setAccentColor(event.target.value)}
          />
        </label>
        <p className="status" role="status">
          {errorMessage ?? (recipe !== null ? `${recipe.primaryColor} / ${recipe.accentColor}` : "Loading…")}
        </p>
      </form>
    </main>
  );
}
