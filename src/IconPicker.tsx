import { ChevronLeft, ChevronRight, Search, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";

import { Button } from "./components/ui/button";
import { SegmentedTabs } from "./components/ui/tabs";
import { Hint } from "./components/ui/tooltip";
import { releaseImageUrl, renderIconSheet, searchIcons, toIpcError, type CollectionInfo, type IconView } from "./ipc";
import { cn } from "./lib/utils";

const COLUMNS = 6;
const ROWS = 9;
export const PAGE_SIZE = COLUMNS * ROWS;
/** Thumbnail cell in CSS pixels; the sheet is rendered at twice that for sharp display. */
const CELL = 40;
const SHEET_SCALE = 2;
const SEARCH_DELAY_MS = 120;
/** Color of single-color icons in the grid. */
const THUMBNAIL_COLOR = "#e4e4e7";
const ALL = "all";

interface IconPickerProps {
  collections: CollectionInfo[];
  selected: IconView | null;
  onSelect: (icon: IconView) => void;
}

interface Page {
  icons: IconView[];
  total: number;
  sheetUrl: string;
}

export function IconPicker({ collections, selected, onSelect }: IconPickerProps) {
  const [collection, setCollection] = useState(ALL);
  const [query, setQuery] = useState("");
  const [offset, setOffset] = useState(0);
  const [page, setPage] = useState<Page | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = latestRequestId.current + 1;
    latestRequestId.current = requestId;

    // A short delay keeps fast typing from rendering a sheet per keystroke.
    const timer = window.setTimeout(() => {
      void (async () => {
        try {
          const result = await searchIcons(collection === ALL ? null : collection, query, offset, PAGE_SIZE);
          const sheetUrl =
            result.icons.length > 0
              ? await renderIconSheet(result.icons, CELL * SHEET_SCALE, COLUMNS, THUMBNAIL_COLOR)
              : "";
          if (latestRequestId.current !== requestId) {
            if (sheetUrl !== "") {
              releaseImageUrl(sheetUrl);
            }
            return;
          }
          setPage((previous) => {
            if (previous !== null && previous.sheetUrl !== "") {
              releaseImageUrl(previous.sheetUrl);
            }
            return { icons: result.icons, total: result.total, sheetUrl };
          });
          setErrorMessage(null);
        } catch (reason: unknown) {
          if (latestRequestId.current === requestId) {
            setErrorMessage(toIpcError(reason).message);
          }
        }
      })();
    }, SEARCH_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, [collection, query, offset]);

  const total = page?.total ?? 0;
  const firstShown = total === 0 ? 0 : offset + 1;
  const lastShown = Math.min(offset + PAGE_SIZE, total);
  const titles = new Map(collections.map((info) => [info.id, info]));
  const shownCollection = collection === ALL ? null : (titles.get(collection) ?? null);

  return (
    <div className="flex flex-1 flex-col gap-2.5">
      <div className="group relative">
        <Search className="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-muted-foreground transition-colors duration-150 group-focus-within:text-foreground" />
        <input
          type="search"
          placeholder="Search icons, logos, brands…"
          aria-label="Search icons"
          value={query}
          maxLength={64}
          spellCheck={false}
          autoComplete="off"
          className="h-8 w-full rounded-md border border-input bg-background pr-8 pl-8 text-[13px] outline-none transition-[border-color,box-shadow] duration-150 placeholder:text-muted-foreground/70 focus:border-ring/60 focus:ring-2 focus:ring-ring/20 [&::-webkit-search-cancel-button]:hidden"
          onChange={(event) => {
            setQuery(event.target.value);
            setOffset(0);
          }}
        />
        {query !== "" && (
          <button
            type="button"
            aria-label="Clear search"
            className="absolute top-1/2 right-1.5 flex size-5 -translate-y-1/2 animate-pop-in items-center justify-center rounded text-muted-foreground outline-none transition-colors duration-150 hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/60"
            onClick={() => {
              setQuery("");
              setOffset(0);
            }}
          >
            <X className="size-3" />
          </button>
        )}
      </div>

      <SegmentedTabs
        label="Icon set"
        value={collection}
        options={[{ value: ALL, label: "All" }, ...collections.map((info) => ({ value: info.id, label: info.label }))]}
        onChange={(next) => {
          setCollection(next);
          setOffset(0);
        }}
      />

      <div
        role="group"
        aria-label="Icons"
        key={page?.sheetUrl ?? "empty"}
        className="grid min-h-[360px] animate-fade-in grid-cols-6 content-start justify-between"
        style={{ gridAutoRows: `${CELL}px` }}
      >
        {page?.icons.map((icon, index) => {
          const isSelected =
            selected !== null && selected.collection === icon.collection && selected.name === icon.name;
          return (
            <Hint
              key={`${icon.collection}/${icon.name}`}
              label={
                <span>
                  {icon.name}
                  <span className="text-muted-foreground"> · {titles.get(icon.collection)?.title ?? icon.collection}</span>
                </span>
              }
            >
              <button
                type="button"
                aria-label={icon.name}
                aria-pressed={isSelected}
                onClick={() => onSelect(icon)}
                className={cn(
                  "size-10 overflow-hidden rounded-md outline-none transition-[background-color,box-shadow,transform] duration-150 ease-out hover:scale-110 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring/60 active:scale-95",
                  isSelected && "bg-accent ring-2 ring-primary",
                )}
              >
                <span
                  className="block size-10 bg-no-repeat"
                  style={{
                    backgroundImage: `url(${page.sheetUrl})`,
                    backgroundSize: `${COLUMNS * CELL}px auto`,
                    backgroundPosition: `-${(index % COLUMNS) * CELL}px -${Math.floor(index / COLUMNS) * CELL}px`,
                  }}
                />
              </button>
            </Hint>
          );
        })}
      </div>

      {errorMessage !== null && (
        <p role="alert" className="text-xs text-destructive">
          {errorMessage}
        </p>
      )}
      {page !== null && total === 0 && errorMessage === null && (
        <p className="text-xs text-muted-foreground">No icons match. Try another word or another set.</p>
      )}

      <div className="mt-auto flex items-center justify-between gap-2 text-xs text-muted-foreground">
        <Hint label="Previous page">
          <Button
            variant="ghost"
            size="icon"
            aria-label="Previous page"
            disabled={offset === 0}
            onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
          >
            <ChevronLeft />
          </Button>
        </Hint>
        <span aria-live="polite" className="tabular-nums">
          {firstShown}–{lastShown} of {total.toLocaleString("en-US")}
        </span>
        <Hint label="Next page">
          <Button
            variant="ghost"
            size="icon"
            aria-label="Next page"
            disabled={lastShown >= total}
            onClick={() => setOffset(offset + PAGE_SIZE)}
          >
            <ChevronRight />
          </Button>
        </Hint>
      </div>

      <p className="text-[11px] leading-snug text-muted-foreground/80">
        {shownCollection !== null
          ? `${shownCollection.title} (${shownCollection.license} license).`
          : collections.map((info) => `${info.title} (${info.license})`).join(", ") + "."}{" "}
        Logos are trademarks of their owners.
      </p>
    </div>
  );
}
