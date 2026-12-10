import { useEffect, useRef, useState } from "react";

import { releaseImageUrl, renderIconSheet, searchIcons, toIpcError, type CollectionInfo } from "./ipc";

const COLUMNS = 6;
const ROWS = 9;
const PAGE_SIZE = COLUMNS * ROWS;
/** Thumbnail cell in CSS pixels; the sheet is rendered at twice that for sharp display. */
const CELL = 40;
const SHEET_SCALE = 2;
const SEARCH_DELAY_MS = 120;

interface IconPickerProps {
  collection: CollectionInfo | null;
  selectedName: string | null;
  /** Thumbnail color, `#rrggbb`, chosen to suit the current theme. */
  thumbnailColor: string;
  onSelect: (name: string) => void;
}

interface Page {
  names: string[];
  total: number;
  sheetUrl: string;
}

export function IconPicker({ collection, selectedName, thumbnailColor, onSelect }: IconPickerProps) {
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
          const result = await searchIcons(query, offset, PAGE_SIZE);
          const sheetUrl =
            result.names.length > 0
              ? await renderIconSheet(result.names, CELL * SHEET_SCALE, COLUMNS, thumbnailColor)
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
            return { names: result.names, total: result.total, sheetUrl };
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
  }, [query, offset, thumbnailColor]);

  const total = page?.total ?? 0;
  const firstShown = total === 0 ? 0 : offset + 1;
  const lastShown = Math.min(offset + PAGE_SIZE, total);

  return (
    <div className="icon-picker">
      <input
        type="search"
        className="icon-search"
        placeholder="Search icons"
        aria-label="Search icons"
        value={query}
        maxLength={64}
        spellCheck={false}
        autoComplete="off"
        onChange={(event) => {
          setQuery(event.target.value);
          setOffset(0);
        }}
      />

      <div className="icon-grid" role="group" aria-label="Icons">
        {page?.names.map((name, index) => (
          <button
            key={name}
            type="button"
            className="icon-cell"
            title={name}
            aria-label={name}
            aria-pressed={name === selectedName}
            onClick={() => onSelect(name)}
          >
            <span
              className="icon-thumbnail"
              style={{
                backgroundImage: `url(${page.sheetUrl})`,
                backgroundSize: `${COLUMNS * CELL}px auto`,
                backgroundPosition: `-${(index % COLUMNS) * CELL}px -${Math.floor(index / COLUMNS) * CELL}px`,
              }}
            />
          </button>
        ))}
      </div>

      {errorMessage !== null && (
        <p className="message message-error" role="alert">
          {errorMessage}
        </p>
      )}
      {page !== null && total === 0 && errorMessage === null && <p className="message">No icons match.</p>}

      <div className="pager">
        <button type="button" disabled={offset === 0} onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}>
          Previous
        </button>
        <span aria-live="polite">
          {firstShown}–{lastShown} of {total}
        </span>
        <button type="button" disabled={lastShown >= total} onClick={() => setOffset(offset + PAGE_SIZE)}>
          Next
        </button>
      </div>

      {collection !== null && (
        <p className="attribution">
          Icons: {collection.title} ({collection.license} license)
        </p>
      )}
    </div>
  );
}
