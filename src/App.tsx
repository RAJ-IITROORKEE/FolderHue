import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { IconPicker } from "./IconPicker";
import {
  SCHEMA_VERSION,
  applyRecipe,
  getAppInfo,
  importEmblem,
  listFolders,
  pickFolders,
  releaseImageUrl,
  removeFolder,
  renderPreview,
  toIpcError,
  undoFolders,
  type AppInfo,
  type EmblemSource,
  type FolderResult,
  type FolderView,
  type Recipe,
} from "./ipc";

const PREVIEW_SIZES = [256, 48, 32, 16] as const;
const DEFAULTS = {
  templateId: "classic",
  primaryColor: "#10b981",
  accentColor: "#047857",
  emblemColor: "#ffffff",
  x: 500,
  y: 610,
  scale: 420,
};
const TEMPLATE_LABELS: Record<string, string> = {
  classic: "Classic",
  sharp: "Sharp",
  pocket: "Pocket",
};

function prefersDark(): boolean {
  return typeof window.matchMedia === "function" && window.matchMedia("(prefers-color-scheme: dark)").matches;
}

export function App() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [templateId, setTemplateId] = useState(DEFAULTS.templateId);
  const [primaryColor, setPrimaryColor] = useState(DEFAULTS.primaryColor);
  const [accentColor, setAccentColor] = useState(DEFAULTS.accentColor);
  const [emblemSource, setEmblemSource] = useState<EmblemSource | null>(null);
  const [emblemLabel, setEmblemLabel] = useState<string | null>(null);
  const [emblemColor, setEmblemColor] = useState(DEFAULTS.emblemColor);
  const [x, setX] = useState(DEFAULTS.x);
  const [y, setY] = useState(DEFAULTS.y);
  const [scale, setScale] = useState(DEFAULTS.scale);

  const [previews, setPreviews] = useState<string[]>([]);
  const [folders, setFolders] = useState<FolderView[]>([]);
  const [results, setResults] = useState<Record<number, FolderResult>>({});
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const latestPreviewId = useRef(0);

  const recipe = useMemo<Recipe>(
    () => ({
      schemaVersion: SCHEMA_VERSION,
      templateId,
      primaryColor,
      accentColor,
      emblem: emblemSource === null ? null : { source: emblemSource, color: emblemColor, x, y, scale },
    }),
    [templateId, primaryColor, accentColor, emblemSource, emblemColor, x, y, scale],
  );

  useEffect(() => {
    getAppInfo()
      .then(setInfo)
      .catch((reason: unknown) => setErrorMessage(toIpcError(reason).message));
    // A folder passed on the command line (context menu) is already listed.
    listFolders()
      .then(setFolders)
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    // Newest request wins: a slow older render must not replace a newer one.
    const requestId = latestPreviewId.current + 1;
    latestPreviewId.current = requestId;

    Promise.all(PREVIEW_SIZES.map((size) => renderPreview(recipe, size)))
      .then((urls) => {
        if (latestPreviewId.current !== requestId) {
          urls.forEach(releaseImageUrl);
          return;
        }
        setPreviews((previous) => {
          previous.forEach(releaseImageUrl);
          return urls;
        });
        setErrorMessage(null);
      })
      .catch((reason: unknown) => {
        if (latestPreviewId.current === requestId) {
          setErrorMessage(toIpcError(reason).message);
        }
      });
  }, [recipe]);

  const run = useCallback(async (action: () => Promise<void>) => {
    setBusy(true);
    setErrorMessage(null);
    try {
      await action();
    } catch (reason: unknown) {
      setErrorMessage(toIpcError(reason).message);
    } finally {
      setBusy(false);
    }
  }, []);

  const showResults = useCallback(async (folderResults: FolderResult[], successText: string) => {
    setResults(Object.fromEntries(folderResults.map((result) => [result.id, result])));
    const failed = folderResults.filter((result) => !result.ok).length;
    setStatusMessage(
      failed === 0 ? successText : `${folderResults.length - failed} done, ${failed} failed. See the folder list.`,
    );
    setFolders(await listFolders());
  }, []);

  const folderIds = folders.map((folder) => folder.id);
  const folderCountLabel = `${folders.length} ${folders.length === 1 ? "folder" : "folders"}`;

  const handleAddFolders = () =>
    run(async () => {
      const selection = await pickFolders();
      setFolders(selection.folders);
      setStatusMessage(selection.rejected.length > 0 ? `Not added: ${selection.rejected.join("; ")}` : null);
    });

  const handleRemoveFolder = (id: number) =>
    run(async () => {
      setFolders(await removeFolder(id));
    });

  const handleImport = () =>
    run(async () => {
      const imported = await importEmblem();
      if (imported !== null) {
        setEmblemSource({ kind: "custom", id: imported.id });
        setEmblemLabel(imported.name);
      }
    });

  const handleApply = () =>
    run(async () => {
      await showResults(await applyRecipe(recipe, folderIds), `Icon applied to ${folderCountLabel}.`);
    });

  const handleUndo = () =>
    run(async () => {
      await showResults(await undoFolders(folderIds), `FoldRune icon removed from ${folderCountLabel}.`);
    });

  const handleReset = () => {
    setTemplateId(DEFAULTS.templateId);
    setPrimaryColor(DEFAULTS.primaryColor);
    setAccentColor(DEFAULTS.accentColor);
    setEmblemColor(DEFAULTS.emblemColor);
    setX(DEFAULTS.x);
    setY(DEFAULTS.y);
    setScale(DEFAULTS.scale);
    setEmblemSource(null);
    setEmblemLabel(null);
  };

  const collection = info?.collections[0] ?? null;
  const selectedLibraryIcon = emblemSource?.kind === "library" ? emblemSource.name : null;
  const hasEmblem = emblemSource !== null;
  const isCustomEmblem = emblemSource?.kind === "custom";

  return (
    <main className="app">
      <header className="app-header">
        <h1>FoldRune</h1>
        {info !== null && <span className="app-version">v{info.version}</span>}
      </header>

      <section className="panel" aria-label="Icon library">
        <h2>Icon</h2>
        <div className="row">
          <button type="button" onClick={handleImport} disabled={busy}>
            Import SVG or PNG…
          </button>
          <button
            type="button"
            disabled={!hasEmblem}
            onClick={() => {
              setEmblemSource(null);
              setEmblemLabel(null);
            }}
          >
            No icon
          </button>
        </div>
        <IconPicker
          collection={collection}
          selectedName={selectedLibraryIcon}
          thumbnailColor={prefersDark() ? "#d7dce2" : "#30363d"}
          onSelect={(name) => {
            setEmblemSource({ kind: "library", collection: collection?.id ?? "lucide", name });
            setEmblemLabel(name);
          }}
        />
      </section>

      <section className="panel preview-panel" aria-label="Preview">
        <div className="preview">
          {previews[0] !== undefined && <img className="preview-large" src={previews[0]} alt="Folder icon preview" />}
          <div className="preview-strip" aria-label="Preview at small sizes">
            {PREVIEW_SIZES.slice(1).map((size, index) => (
              <figure key={size}>
                {previews[index + 1] !== undefined && (
                  <img src={previews[index + 1]} width={size} height={size} alt={`Preview at ${size} pixels`} />
                )}
                <figcaption>{size}</figcaption>
              </figure>
            ))}
          </div>
        </div>

        <div className="folders">
          <div className="row row-spread">
            <h2>Folders</h2>
            <button type="button" onClick={handleAddFolders} disabled={busy}>
              Add folders…
            </button>
          </div>
          {folders.length === 0 ? (
            <p className="message">Add the folders you want to customize.</p>
          ) : (
            <ul className="folder-list">
              {folders.map((folder) => {
                const result = results[folder.id];
                return (
                  <li key={folder.id}>
                    <div className="folder-line">
                      <span className="folder-name" title={folder.path}>
                        {folder.name}
                      </span>
                      {folder.customized && <span className="badge">FoldRune icon</span>}
                      <button
                        type="button"
                        className="icon-button"
                        aria-label={`Remove ${folder.name} from the list`}
                        disabled={busy}
                        onClick={() => handleRemoveFolder(folder.id)}
                      >
                        ×
                      </button>
                    </div>
                    <div className="folder-path">{folder.path}</div>
                    {result !== undefined && (
                      <div className={result.ok ? "message" : "message message-error"}>{result.message}</div>
                    )}
                  </li>
                );
              })}
            </ul>
          )}
        </div>
      </section>

      <section className="panel" aria-label="Appearance">
        <h2>Folder</h2>
        <div className="segmented" role="group" aria-label="Folder shape">
          {(info?.templates ?? [DEFAULTS.templateId]).map((id) => (
            <button key={id} type="button" aria-pressed={id === templateId} onClick={() => setTemplateId(id)}>
              {TEMPLATE_LABELS[id] ?? id}
            </button>
          ))}
        </div>
        <label className="field">
          Folder color
          <input type="color" value={primaryColor} onChange={(event) => setPrimaryColor(event.target.value)} />
        </label>
        <label className="field">
          Tab color
          <input type="color" value={accentColor} onChange={(event) => setAccentColor(event.target.value)} />
        </label>

        <h2>Icon placement</h2>
        <p className="message">{hasEmblem ? `Selected: ${emblemLabel ?? "icon"}` : "No icon selected."}</p>
        <label className="field">
          Icon color
          <input
            type="color"
            value={emblemColor}
            disabled={!hasEmblem || isCustomEmblem}
            onChange={(event) => setEmblemColor(event.target.value)}
          />
        </label>
        <label className="field field-slider">
          Horizontal
          <input type="range" min={0} max={1000} step={5} value={x} disabled={!hasEmblem} onChange={(event) => setX(Number(event.target.value))} />
        </label>
        <label className="field field-slider">
          Vertical
          <input type="range" min={0} max={1000} step={5} value={y} disabled={!hasEmblem} onChange={(event) => setY(Number(event.target.value))} />
        </label>
        <label className="field field-slider">
          Size
          <input type="range" min={100} max={1000} step={5} value={scale} disabled={!hasEmblem} onChange={(event) => setScale(Number(event.target.value))} />
        </label>
        <button type="button" onClick={handleReset}>
          Reset
        </button>
      </section>

      <footer className="action-bar">
        <p className={errorMessage !== null ? "message message-error" : "message"} role="status">
          {errorMessage ?? statusMessage ?? ""}
        </p>
        <button type="button" onClick={handleUndo} disabled={busy || folders.length === 0}>
          Remove FoldRune icon
        </button>
        <button type="button" className="primary" onClick={handleApply} disabled={busy || folders.length === 0}>
          Apply to {folderCountLabel}
        </button>
      </footer>
    </main>
  );
}
