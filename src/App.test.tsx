import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App";
import * as ipc from "./ipc";
import type { FolderView, Recipe } from "./ipc";

// The backend is mocked: these tests cover UI behavior only, never Rust
// validation, rendering or anything about Windows Explorer.
vi.mock("./ipc", async (importOriginal) => {
  const original = await importOriginal<typeof import("./ipc")>();
  return {
    ...original,
    getAppInfo: vi.fn(),
    renderPreview: vi.fn(),
    renderIconSheet: vi.fn(),
    searchIcons: vi.fn(),
    importEmblem: vi.fn(),
    pickFolders: vi.fn(),
    listFolders: vi.fn(),
    removeFolder: vi.fn(),
    applyRecipe: vi.fn(),
    undoFolders: vi.fn(),
    releaseImageUrl: vi.fn(),
  };
});

const mocked = vi.mocked(ipc);

const PHOTOS: FolderView = { id: 7, name: "Photos", path: "D:\\Sandbox\\Photos", customized: false };

function lastRecipe(): Recipe | undefined {
  return mocked.renderPreview.mock.calls.at(-1)?.[0];
}

describe("App", () => {
  beforeEach(() => {
    mocked.getAppInfo.mockResolvedValue({
      name: "FoldRune",
      version: "0.0.1",
      templates: ["classic", "sharp", "pocket"],
      collections: [{ id: "lucide", title: "Lucide", license: "ISC", sourceUrl: "https://example.invalid" }],
    });
    mocked.renderPreview.mockImplementation((_recipe, size) => Promise.resolve(`blob:preview-${size}`));
    mocked.renderIconSheet.mockResolvedValue("blob:sheet");
    mocked.searchIcons.mockResolvedValue({ total: 2, names: ["star", "folder-heart"] });
    mocked.listFolders.mockResolvedValue([]);
  });

  afterEach(() => {
    cleanup();
    vi.resetAllMocks();
  });

  it("shows the rendered preview and the version", async () => {
    render(<App />);

    const preview = await screen.findByAltText("Folder icon preview");
    expect(preview.getAttribute("src")).toBe("blob:preview-256");
    expect(await screen.findByText("v0.0.1")).toBeTruthy();
    expect(lastRecipe()).toMatchObject({ templateId: "classic", emblem: null });
  });

  it("re-renders with the chosen template and library icon", async () => {
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    fireEvent.click(await screen.findByRole("button", { name: "Pocket" }));
    fireEvent.click(await screen.findByRole("button", { name: "star" }));

    await waitFor(() => {
      expect(lastRecipe()).toMatchObject({
        templateId: "pocket",
        emblem: { source: { kind: "library", collection: "lucide", name: "star" } },
      });
    });
    expect(screen.getByText("Selected: star")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "No icon" }));
    await waitFor(() => expect(lastRecipe()?.emblem).toBeNull());
  });

  it("searches the library with the typed query", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "star" });

    fireEvent.change(screen.getByLabelText("Search icons"), { target: { value: "heart" } });

    await waitFor(() => expect(mocked.searchIcons).toHaveBeenLastCalledWith("heart", 0, 54));
  });

  it("keeps apply disabled until a folder is listed, then applies and reports", async () => {
    mocked.pickFolders.mockResolvedValue({ folders: [PHOTOS], rejected: ["Windows: system folders are not supported"] });
    mocked.applyRecipe.mockResolvedValue([{ id: 7, ok: true, message: "Icon applied." }]);
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    const applyButton = screen.getByRole("button", { name: "Apply to 0 folders" });
    expect(applyButton.hasAttribute("disabled")).toBe(true);

    fireEvent.click(screen.getByRole("button", { name: "Add folders…" }));
    expect(await screen.findByText("Photos")).toBeTruthy();
    expect(screen.getByText("Not added: Windows: system folders are not supported")).toBeTruthy();

    mocked.listFolders.mockResolvedValue([{ ...PHOTOS, customized: true }]);
    fireEvent.click(screen.getByRole("button", { name: "Apply to 1 folder" }));

    expect(await screen.findByText("Icon applied to 1 folder.")).toBeTruthy();
    expect(mocked.applyRecipe).toHaveBeenCalledWith(expect.objectContaining({ templateId: "classic" }), [7]);
    expect(await screen.findByText("FoldRune icon")).toBeTruthy();
    expect(screen.getByText("Icon applied.")).toBeTruthy();
  });

  it("shows per-folder failures and backend errors", async () => {
    mocked.listFolders.mockResolvedValue([PHOTOS]);
    mocked.undoFolders.mockResolvedValue([{ id: 7, ok: false, message: "The folder could not be changed." }]);
    render(<App />);
    expect(await screen.findByText("Photos")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Remove FoldRune icon" }));
    expect(await screen.findByText("0 done, 1 failed. See the folder list.")).toBeTruthy();
    expect(screen.getByText("The folder could not be changed.")).toBeTruthy();

    mocked.applyRecipe.mockRejectedValue({ code: "emblem_missing", message: "the recipe uses an icon that is not available" });
    fireEvent.click(screen.getByRole("button", { name: "Apply to 1 folder" }));
    expect(await screen.findByText("the recipe uses an icon that is not available")).toBeTruthy();
  });

  it("uses an imported image as the icon", async () => {
    mocked.importEmblem.mockResolvedValue({ id: 3, name: "logo.svg" });
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    fireEvent.click(screen.getByRole("button", { name: "Import SVG or PNG…" }));

    expect(await screen.findByText("Selected: logo.svg")).toBeTruthy();
    await waitFor(() => expect(lastRecipe()?.emblem?.source).toEqual({ kind: "custom", id: 3 }));
  });
});
