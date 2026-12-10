// The only module that talks to the Rust backend. Types mirror
// crates/folderhue-core and src-tauri/src/commands.rs (camelCase over IPC).
// Validation happens in Rust; nothing here is a security boundary.
// The UI never handles file paths: folders and imported images are picked in
// native dialogs opened by Rust and referred to by opaque ids.

import { invoke } from "@tauri-apps/api/core";

export const SCHEMA_VERSION = 1;

export type EmblemSource =
  | { kind: "library"; collection: string; name: string }
  | { kind: "custom"; id: number };

export interface Emblem {
  source: EmblemSource;
  /** Tint for library icons, `#rrggbb`. Imported images keep their colors. */
  color: string;
  /** Center and size in thousandths of the icon's side. */
  x: number;
  y: number;
  scale: number;
}

export interface Recipe {
  schemaVersion: number;
  templateId: string;
  primaryColor: string;
  accentColor: string;
  emblem: Emblem | null;
}

/** How a library icon is drawn: one chosen color (`stroke`, `fill`) or its own colors (`color`). */
export type IconStyle = "stroke" | "fill" | "color";

export interface CollectionInfo {
  id: string;
  title: string;
  /** Short label for the collection picker. */
  label: string;
  license: string;
  sourceUrl: string;
  style: IconStyle;
}

export interface AppInfo {
  name: string;
  version: string;
  templates: string[];
  collections: CollectionInfo[];
}

export interface IpcError {
  code: string;
  message: string;
}

/** One icon in a search result. */
export interface IconView {
  collection: string;
  name: string;
  style: IconStyle;
  /** Suggested color (a brand color) for icons drawn in one color. */
  color: string | null;
}

export interface IconPage {
  total: number;
  icons: IconView[];
}

export interface FolderView {
  id: number;
  name: string;
  /** Display only. */
  path: string;
  customized: boolean;
}

export interface FolderSelection {
  folders: FolderView[];
  rejected: string[];
}

export interface FolderResult {
  id: number;
  ok: boolean;
  message: string;
}

export interface ImportedEmblem {
  id: number;
  name: string;
}

function toImageUrl(png: ArrayBuffer): string {
  return URL.createObjectURL(new Blob([png], { type: "image/png" }));
}

/** Frees an image URL returned by this module. */
export function releaseImageUrl(url: string): void {
  URL.revokeObjectURL(url);
}

export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

/** Tells the backend the first render is committed (startup measurement only). */
export function reportUiReady(): Promise<void> {
  return invoke<void>("ui_ready");
}

/** Renders the recipe in Rust and returns an image URL; release it when done. */
export async function renderPreview(recipe: Recipe, size: number): Promise<string> {
  return toImageUrl(await invoke<ArrayBuffer>("render_preview", { recipe, size }));
}

/** Searches one collection, or all of them when `collection` is `null`. */
export function searchIcons(
  collection: string | null,
  query: string,
  offset: number,
  limit: number,
): Promise<IconPage> {
  return invoke<IconPage>("search_icons", { collection, query, offset, limit });
}

/**
 * Renders one image holding thumbnails for `icons`, laid out in a grid.
 * `color` is used for icons drawn in one color.
 */
export async function renderIconSheet(
  icons: IconView[],
  cell: number,
  columns: number,
  color: string,
): Promise<string> {
  const keys = icons.map((icon) => ({ collection: icon.collection, name: icon.name }));
  return toImageUrl(await invoke<ArrayBuffer>("icon_sheet", { icons: keys, cell, columns, color }));
}

/** Opens the native file picker. Resolves to `null` when cancelled. */
export function importEmblem(): Promise<ImportedEmblem | null> {
  return invoke<ImportedEmblem | null>("import_emblem");
}

/** Opens the native folder picker and returns the updated folder list. */
export function pickFolders(): Promise<FolderSelection> {
  return invoke<FolderSelection>("pick_folders");
}

export function listFolders(): Promise<FolderView[]> {
  return invoke<FolderView[]>("list_folders");
}

export function removeFolder(id: number): Promise<FolderView[]> {
  return invoke<FolderView[]>("remove_folder", { id });
}

export function applyRecipe(recipe: Recipe, folderIds: number[]): Promise<FolderResult[]> {
  return invoke<FolderResult[]>("apply_recipe", { recipe, folderIds });
}

export function undoFolders(folderIds: number[]): Promise<FolderResult[]> {
  return invoke<FolderResult[]>("undo_folders", { folderIds });
}

/** Narrows an unknown rejection to the backend's error shape. */
export function toIpcError(reason: unknown): IpcError {
  if (typeof reason === "object" && reason !== null) {
    const candidate = reason as Record<string, unknown>;
    if (typeof candidate.code === "string" && typeof candidate.message === "string") {
      return { code: candidate.code, message: candidate.message };
    }
  }
  return { code: "unexpected", message: "Unexpected error from the FolderHue backend." };
}
