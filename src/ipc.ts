// The only module that talks to the Rust backend. Types mirror
// crates/foldrune-core and src-tauri/src/commands.rs (camelCase over IPC).
// Validation happens in Rust; nothing here is a security boundary.

import { invoke } from "@tauri-apps/api/core";

export const SCHEMA_VERSION = 1;

export interface RecipeInput {
  schemaVersion: number;
  templateId: string;
  primaryColor: string;
  accentColor: string;
}

/** Normalized by Rust: colors are always lowercase `#rrggbb`. */
export interface StyleRecipe {
  schemaVersion: number;
  templateId: string;
  primaryColor: string;
  accentColor: string;
}

export interface AppInfo {
  name: string;
  version: string;
}

export interface IpcError {
  code: string;
  message: string;
}

export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

export function normalizeRecipe(recipe: RecipeInput): Promise<StyleRecipe> {
  return invoke<StyleRecipe>("normalize_recipe", { recipe });
}

/** Tells the backend the first frame is on screen (startup measurement only). */
export function reportUiReady(): Promise<void> {
  return invoke<void>("ui_ready");
}

/** Narrows an unknown rejection to the backend's error shape. */
export function toIpcError(reason: unknown): IpcError {
  if (typeof reason === "object" && reason !== null) {
    const candidate = reason as Record<string, unknown>;
    if (typeof candidate.code === "string" && typeof candidate.message === "string") {
      return { code: candidate.code, message: candidate.message };
    }
  }
  return { code: "unexpected", message: "Unexpected error from the FoldRune backend." };
}
