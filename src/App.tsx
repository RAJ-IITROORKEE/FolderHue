import { Check, FolderPlus, ImageOff, Loader2, Moon, RotateCcw, Sun, Undo2, Upload, X } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";

import { Button } from "./components/ui/button";
import { Slider } from "./components/ui/slider";
import { SegmentedTabs } from "./components/ui/tabs";
import { Hint, TooltipProvider } from "./components/ui/tooltip";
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
  type IconView,
  type Recipe,
} from "./ipc";
import { cn } from "./lib/utils";
import { HUES, SHADE_NAMES, tabColorFor } from "./palette";

const PREVIEW_SIZES = [256, 48, 32, 16] as const;
/** Template id of the style that draws the icon alone, without a folder. */
const ICON_ONLY = "none";
const DEFAULT_FOLDER_COLOR = "#047857";
const FOLDER_PLACEMENT = { x: 500, y: 610, scale: 420 };
const ICON_ONLY_PLACEMENT = { x: 500, y: 500, scale: 900 };
const ICON_COLORS = ["#ffffff", "#e4e4e7", "#18181b"] as const;
const SHAPE_LABELS: Record<string, string> = {
  classic: "Classic",
  sharp: "Sharp",
  pocket: "Pocket",
};

type Mode = "folder" | "icon";
type ChosenIcon = { kind: "library"; icon: IconView } | { kind: "custom"; id: number; name: string };

function SectionTitle({ children }: { children: ReactNode }) {
  return <h2 className="text-[11px] font-semibold tracking-wider text-muted-foreground uppercase">{children}</h2>;
}

function Panel({ label, className, children }: { label: string; className?: string; children: ReactNode }) {
  return (
    <section
      aria-label={label}
      className={cn(
        // Children keep their height; the panel scrolls instead of squeezing them.
        "flex min-h-0 animate-rise-in flex-col gap-3 overflow-y-auto rounded-xl border bg-card p-3 shadow-sm shadow-black/30 [&>*]:shrink-0",
        className,
      )}
    >
      {children}
    </section>
  );
}

function ColorField({
  label,
  value,
  disabled = false,
  onChange,
}: {
  label: string;
  value: string;
  disabled?: boolean;
  onChange: (value: string) => void;
}) {
  return (
    <label className={cn("flex items-center justify-between gap-2 text-xs text-muted-foreground", disabled && "opacity-45")}>
      {label}
      <span className="flex items-center gap-2">
        <span className="font-mono text-[11px] tabular-nums">{value}</span>
        <input
          type="color"
          value={value}
          disabled={disabled}
          onChange={(event) => onChange(event.target.value)}
          className="h-6 w-9 cursor-pointer rounded-md border border-input bg-transparent p-0.5 outline-none transition-[border-color,box-shadow] duration-150 hover:border-ring/60 focus-visible:ring-2 focus-visible:ring-ring/60 disabled:cursor-default"
        />
      </span>
    </label>
  );
}

function Swatch({
  color,
  label,
  selected,
  disabled = false,
  onSelect,
}: {
  color: string;
  label: string;
  selected: boolean;
  disabled?: boolean;
  onSelect: () => void;
}) {
  return (
    <Hint label={label}>
      <button
        type="button"
        aria-label={label}
        aria-pressed={selected}
        disabled={disabled}
        onClick={onSelect}
        style={{ backgroundColor: color }}
        className={cn(
          "size-[18px] rounded-[5px] border border-white/10 outline-none transition-[transform,box-shadow] duration-150 ease-out hover:scale-125 focus-visible:ring-2 focus-visible:ring-ring active:scale-95 disabled:pointer-events-none",
          selected && "scale-110 ring-2 ring-foreground ring-offset-2 ring-offset-card",
        )}
      />
    </Hint>
  );
}

export function App() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [mode, setMode] = useState<Mode>("folder");
  const [shape, setShape] = useState("classic");
  const [primaryColor, setPrimaryColor] = useState(DEFAULT_FOLDER_COLOR);
  const [accentColor, setAccentColor] = useState(tabColorFor(DEFAULT_FOLDER_COLOR));
  /** While true, the tab color follows the folder color. */
  const [tabLinked, setTabLinked] = useState(true);
  const [chosenIcon, setChosenIcon] = useState<ChosenIcon | null>(null);
  const [emblemColor, setEmblemColor] = useState<string>(ICON_COLORS[0]);
  const [placement, setPlacement] = useState(FOLDER_PLACEMENT);

  const [previews, setPreviews] = useState<string[]>([]);
  const [lightBackdrop, setLightBackdrop] = useState(false);
  const [folders, setFolders] = useState<FolderView[]>([]);
  const [results, setResults] = useState<Record<number, FolderResult>>({});
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const latestPreviewId = useRef(0);

  const iconOnly = mode === "icon";
  const libraryIcon = chosenIcon?.kind === "library" ? chosenIcon.icon : null;
  const brandColor = libraryIcon?.style === "fill" ? libraryIcon.color : null;
  /** Full-color library icons and imported images keep their own colors. */
  const tintable = libraryIcon !== null && libraryIcon.style !== "color";
  const canRender = !(iconOnly && chosenIcon === null);

  const recipe = useMemo<Recipe>(() => {
    let source: EmblemSource | null = null;
    if (chosenIcon?.kind === "library") {
      source = { kind: "library", collection: chosenIcon.icon.collection, name: chosenIcon.icon.name };
    } else if (chosenIcon?.kind === "custom") {
      source = { kind: "custom", id: chosenIcon.id };
    }
    return {
      schemaVersion: SCHEMA_VERSION,
      templateId: iconOnly ? ICON_ONLY : shape,
      primaryColor,
      accentColor,
      emblem: source === null ? null : { source, color: emblemColor, ...placement },
    };
  }, [iconOnly, shape, primaryColor, accentColor, chosenIcon, emblemColor, placement]);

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

    if (!canRender) {
      setPreviews((previous) => {
        previous.forEach(releaseImageUrl);
        return [];
      });
      return;
    }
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
  }, [recipe, canRender]);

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

  const chooseFolderColor = (color: string) => {
    setPrimaryColor(color);
    if (tabLinked) {
      setAccentColor(tabColorFor(color));
    }
  };

  const chooseMode = (next: Mode) => {
    setMode(next);
    setPlacement(next === "icon" ? ICON_ONLY_PLACEMENT : FOLDER_PLACEMENT);
    // On its own a brand logo looks right in its brand color; on a folder, white reads best.
    setEmblemColor(next === "icon" && brandColor !== null ? brandColor : ICON_COLORS[0]);
  };

  const chooseLibraryIcon = (icon: IconView) => {
    setChosenIcon({ kind: "library", icon });
    if (iconOnly && icon.style === "fill" && icon.color !== null) {
      setEmblemColor(icon.color);
    }
  };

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
        setChosenIcon({ kind: "custom", id: imported.id, name: imported.name });
      }
    });

  const handleApply = () =>
    run(async () => {
      await showResults(await applyRecipe(recipe, folderIds), `Icon applied to ${folderCountLabel}.`);
    });

  const handleUndo = () =>
    run(async () => {
      await showResults(await undoFolders(folderIds), `FolderHue icon removed from ${folderCountLabel}.`);
    });

  const handleReset = () => {
    setShape("classic");
    setPrimaryColor(DEFAULT_FOLDER_COLOR);
    setAccentColor(tabColorFor(DEFAULT_FOLDER_COLOR));
    setTabLinked(true);
    setEmblemColor(iconOnly && brandColor !== null ? brandColor : ICON_COLORS[0]);
    setPlacement(iconOnly ? ICON_ONLY_PLACEMENT : FOLDER_PLACEMENT);
  };

  const shapes = (info?.templates ?? ["classic"]).filter((id) => id !== ICON_ONLY);
  const chosenLabel =
    chosenIcon === null ? null : chosenIcon.kind === "library" ? chosenIcon.icon.name : chosenIcon.name;
  const applyDisabled = busy || folders.length === 0 || !canRender;

  return (
    <TooltipProvider delayDuration={250} skipDelayDuration={150}>
      <main className="grid h-screen grid-cols-[292px_minmax(0,1fr)_256px] grid-rows-[auto_minmax(0,1fr)_auto] gap-2.5 p-2.5">
        <header className="col-span-full flex items-center gap-2 px-0.5">
          <svg viewBox="0 0 256 256" className="size-5" aria-hidden="true">
            <path
              d="M20 70a22 22 0 0 1 22-22h52a22 22 0 0 1 15.600 6.500L122 67h92a22 22 0 0 1 22 22v50H20z"
              fill="#64748b"
            />
            <rect x="20" y="84" width="216" height="128" rx="26" fill="#1e293b" stroke="#64748b" strokeWidth="4" />
            <g fill="none" strokeWidth="18">
              <path d="M128 114A34 34 0 0 1 157.445 131" stroke="#f43f5e" />
              <path d="M157.445 131A34 34 0 0 1 157.445 165" stroke="#f59e0b" />
              <path d="M157.445 165A34 34 0 0 1 128 182" stroke="#22c55e" />
              <path d="M128 182A34 34 0 0 1 98.555 165" stroke="#06b6d4" />
              <path d="M98.555 165A34 34 0 0 1 98.555 131" stroke="#6366f1" />
              <path d="M98.555 131A34 34 0 0 1 128 114" stroke="#d946ef" />
            </g>
          </svg>
          <h1 className="text-sm font-semibold tracking-tight">FolderHue</h1>
          {info !== null && <span className="text-xs text-muted-foreground">v{info.version}</span>}
        </header>

        <Panel label="Icon library">
          <div className="flex items-center justify-between gap-2">
            <SectionTitle>Icon</SectionTitle>
            <div className="flex items-center gap-1.5">
              <Hint label="Use your own SVG or PNG image">
                <Button size="sm" variant="outline" onClick={handleImport} disabled={busy}>
                  <Upload />
                  Import
                </Button>
              </Hint>
              <Hint label="Remove the icon">
                <Button size="sm" variant="ghost" disabled={chosenIcon === null} onClick={() => setChosenIcon(null)}>
                  <ImageOff />
                  No icon
                </Button>
              </Hint>
            </div>
          </div>
          <IconPicker collections={info?.collections ?? []} selected={libraryIcon} onSelect={chooseLibraryIcon} />
        </Panel>

        <Panel label="Preview" className="gap-3.5">
          <div
            className={cn(
              "relative flex min-h-[236px] items-end justify-center gap-6 rounded-lg border px-4 py-5 transition-colors duration-200",
              lightBackdrop ? "preview-light" : "preview-dark",
            )}
          >
            {previews[0] !== undefined ? (
              <>
                <img
                  key={previews[0]}
                  src={previews[0]}
                  alt="Folder icon preview"
                  className="size-48 animate-pop-in"
                />
                <div className="flex items-end gap-4" aria-label="Preview at small sizes">
                  {PREVIEW_SIZES.slice(1).map((size, index) => (
                    <figure key={size} className="m-0 flex flex-col items-center gap-1.5">
                      {previews[index + 1] !== undefined && (
                        <img src={previews[index + 1]} width={size} height={size} alt={`Preview at ${size} pixels`} />
                      )}
                      <figcaption
                        className={cn("text-[10px] tabular-nums", lightBackdrop ? "text-zinc-500" : "text-muted-foreground")}
                      >
                        {size}
                      </figcaption>
                    </figure>
                  ))}
                </div>
              </>
            ) : (
              <p className={cn("self-center text-xs", lightBackdrop ? "text-zinc-500" : "text-muted-foreground")}>
                {canRender ? "Rendering…" : "Choose an icon to use on its own."}
              </p>
            )}
            <Hint label={lightBackdrop ? "Preview on a dark background" : "Preview on a light background"}>
              <Button
                variant="ghost"
                size="icon"
                aria-label="Switch preview background"
                className={cn("absolute top-2 right-2", lightBackdrop && "text-zinc-600 hover:bg-zinc-200 hover:text-zinc-900")}
                onClick={() => setLightBackdrop(!lightBackdrop)}
              >
                {lightBackdrop ? <Moon /> : <Sun />}
              </Button>
            </Hint>
          </div>

          <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between">
              <SectionTitle>Folders</SectionTitle>
              <Button size="sm" variant="outline" onClick={handleAddFolders} disabled={busy}>
                <FolderPlus />
                Add folders
              </Button>
            </div>
            {folders.length === 0 ? (
              <p className="rounded-lg border border-dashed px-3 py-6 text-center text-xs text-muted-foreground">
                Add the folders you want to customize, or right-click a folder in Explorer and choose
                “Customize with FolderHue”.
              </p>
            ) : (
              <ul className="m-0 flex list-none flex-col gap-1.5 p-0">
                {folders.map((folder) => {
                  const result = results[folder.id];
                  return (
                    <li
                      key={folder.id}
                      className="animate-rise-in rounded-lg border bg-background/40 px-2.5 py-2 transition-colors duration-150 hover:bg-accent/40"
                    >
                      <div className="flex items-center gap-2">
                        <span className="min-w-0 flex-1 truncate font-medium">{folder.name}</span>
                        {folder.customized && (
                          <span className="flex animate-pop-in items-center gap-1 rounded-full border border-success/40 bg-success/10 px-1.5 py-px text-[10px] font-medium text-success">
                            <Check className="size-2.5" />
                            FolderHue icon
                          </span>
                        )}
                        <Hint label="Remove from this list">
                          <Button
                            variant="ghost"
                            size="icon"
                            className="size-6"
                            aria-label={`Remove ${folder.name} from the list`}
                            disabled={busy}
                            onClick={() => handleRemoveFolder(folder.id)}
                          >
                            <X />
                          </Button>
                        </Hint>
                      </div>
                      <div className="truncate text-[11px] text-muted-foreground" title={folder.path}>
                        {folder.path}
                      </div>
                      {result !== undefined && (
                        <div className={cn("mt-1 animate-fade-in text-xs", result.ok ? "text-success" : "text-destructive")}>
                          {result.message}
                        </div>
                      )}
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        </Panel>

        <Panel label="Appearance">
          <SectionTitle>Style</SectionTitle>
          <SegmentedTabs<Mode>
            label="Style"
            value={mode}
            options={[
              { value: "folder", label: "Folder + icon" },
              { value: "icon", label: "Icon only" },
            ]}
            onChange={chooseMode}
          />

          {!iconOnly && (
            <div className="flex animate-fade-in flex-col gap-3">
              <div className="flex gap-1" role="group" aria-label="Folder shape">
                {shapes.map((id) => (
                  <Button
                    key={id}
                    size="sm"
                    variant={id === shape ? "default" : "outline"}
                    aria-pressed={id === shape}
                    className="flex-1"
                    onClick={() => setShape(id)}
                  >
                    {SHAPE_LABELS[id] ?? id}
                  </Button>
                ))}
              </div>

              <SectionTitle>Folder color</SectionTitle>
              <div className="grid grid-flow-col grid-rows-5 justify-between gap-y-[3px]" role="group" aria-label="Folder color presets">
                {HUES.map((hue) =>
                  hue.shades.map((color, index) => (
                    <Swatch
                      key={color}
                      color={color}
                      label={`${hue.name}, ${SHADE_NAMES[index] ?? ""}`}
                      selected={color === primaryColor}
                      onSelect={() => chooseFolderColor(color)}
                    />
                  )),
                )}
              </div>
              <ColorField label="Custom folder color" value={primaryColor} onChange={chooseFolderColor} />
              <ColorField
                label="Tab color"
                value={accentColor}
                onChange={(color) => {
                  setAccentColor(color);
                  setTabLinked(false);
                }}
              />
            </div>
          )}

          <SectionTitle>Icon</SectionTitle>
          <p className="truncate text-xs text-muted-foreground">
            {chosenLabel === null ? "No icon selected." : `Selected: ${chosenLabel}`}
          </p>
          <div className={cn("flex items-center justify-between gap-2 transition-opacity duration-150", !tintable && "opacity-45")}>
            <span className="text-xs text-muted-foreground">Icon color</span>
            <div className="flex items-center gap-1.5">
              {ICON_COLORS.map((color) => (
                <Swatch
                  key={color}
                  color={color}
                  label={`Icon color ${color}`}
                  selected={tintable && color === emblemColor}
                  disabled={!tintable}
                  onSelect={() => setEmblemColor(color)}
                />
              ))}
              {brandColor !== null && (
                <Swatch
                  color={brandColor}
                  label="Brand color"
                  selected={brandColor === emblemColor}
                  onSelect={() => setEmblemColor(brandColor)}
                />
              )}
              <input
                type="color"
                aria-label="Custom icon color"
                value={emblemColor}
                disabled={!tintable}
                onChange={(event) => setEmblemColor(event.target.value)}
                className="h-6 w-9 cursor-pointer rounded-md border border-input bg-transparent p-0.5 outline-none transition-[border-color,box-shadow] duration-150 hover:border-ring/60 focus-visible:ring-2 focus-visible:ring-ring/60 disabled:cursor-default"
              />
            </div>
          </div>
          {chosenIcon !== null && !tintable && (
            <p className="animate-fade-in text-[11px] text-muted-foreground/80">This icon keeps its own colors.</p>
          )}

          <Slider
            label="Horizontal position"
            value={placement.x}
            min={0}
            max={1000}
            step={5}
            disabled={chosenIcon === null}
            onChange={(x) => setPlacement((current) => ({ ...current, x }))}
          />
          <Slider
            label="Vertical position"
            value={placement.y}
            min={0}
            max={1000}
            step={5}
            disabled={chosenIcon === null}
            onChange={(y) => setPlacement((current) => ({ ...current, y }))}
          />
          <Slider
            label="Size"
            value={placement.scale}
            min={100}
            max={1000}
            step={5}
            disabled={chosenIcon === null}
            onChange={(scale) => setPlacement((current) => ({ ...current, scale }))}
          />
          <Button variant="outline" size="sm" onClick={handleReset}>
            <RotateCcw />
            Reset
          </Button>
        </Panel>

        <footer className="col-span-full flex items-center gap-2 px-0.5">
          <p
            role="status"
            className={cn(
              "min-w-0 flex-1 truncate text-xs transition-colors duration-150",
              errorMessage !== null ? "text-destructive" : "text-muted-foreground",
            )}
          >
            {errorMessage ?? statusMessage ?? ""}
          </p>
          <Hint label="Put the listed folders back as they were">
            <Button variant="outline" onClick={handleUndo} disabled={busy || folders.length === 0}>
              <Undo2 />
              Remove FolderHue icon
            </Button>
          </Hint>
          <Button variant="default" onClick={handleApply} disabled={applyDisabled}>
            {busy ? <Loader2 className="animate-spin" /> : <Check />}
            Apply to {folderCountLabel}
          </Button>
        </footer>
      </main>
    </TooltipProvider>
  );
}
