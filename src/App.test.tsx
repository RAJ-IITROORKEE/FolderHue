import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App";
import * as ipc from "./ipc";
import type { FolderView, IconView, Recipe } from "./ipc";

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
const STAR: IconView = { collection: "lucide", name: "star", style: "stroke", color: null };
const PYTHON: IconView = { collection: "devicon", name: "python", style: "color", color: "#ffd845" };
const AUTOCAD: IconView = { collection: "simple-icons", name: "autocad", style: "fill", color: "#e51050" };

function lastRecipe(): Recipe | undefined {
  return mocked.renderPreview.mock.calls.at(-1)?.[0];
}

/** Radix tabs switch on mouse down, not on click. */
function chooseTab(name: string): void {
  fireEvent.mouseDown(screen.getByRole("tab", { name }), { button: 0 });
}

describe("App", () => {
  beforeEach(() => {
    mocked.getAppInfo.mockResolvedValue({
      name: "FolderHue",
      version: "0.2.0",
      templates: ["classic", "sharp", "pocket", "none"],
      collections: [
        { id: "lucide", title: "Lucide", label: "Line", license: "ISC", sourceUrl: "https://example.invalid", style: "stroke" },
        { id: "devicon", title: "Devicon", label: "Dev", license: "MIT", sourceUrl: "https://example.invalid", style: "color" },
        { id: "simple-icons", title: "Simple Icons", label: "Brands", license: "CC0-1.0", sourceUrl: "https://example.invalid", style: "fill" },
      ],
    });
    mocked.renderPreview.mockImplementation((_recipe, size) => Promise.resolve(`blob:preview-${size}`));
    mocked.renderIconSheet.mockResolvedValue("blob:sheet");
    mocked.searchIcons.mockResolvedValue({ total: 3, icons: [STAR, PYTHON, AUTOCAD] });
    mocked.listFolders.mockResolvedValue([]);
  });

  afterEach(() => {
    cleanup();
    vi.resetAllMocks();
  });

  it("shows the rendered preview, the version and a dark default color", async () => {
    render(<App />);

    const preview = await screen.findByAltText("Folder icon preview");
    expect(preview.getAttribute("src")).toBe("blob:preview-256");
    expect(await screen.findByText("v0.2.0")).toBeTruthy();
    expect(lastRecipe()).toMatchObject({ templateId: "classic", primaryColor: "#047857", emblem: null });
  });

  it("re-renders with the chosen shape and library icon", async () => {
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    fireEvent.click(await screen.findByRole("button", { name: "Pocket" }));
    fireEvent.click(await screen.findByRole("button", { name: "star" }));

    await waitFor(() => {
      expect(lastRecipe()).toMatchObject({
        templateId: "pocket",
        emblem: { source: { kind: "library", collection: "lucide", name: "star" }, color: "#ffffff", y: 610 },
      });
    });
    expect(screen.getByText("Selected: star")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "No icon" }));
    await waitFor(() => expect(lastRecipe()?.emblem).toBeNull());
  });

  it("applies a preset color and darkens the tab to match", async () => {
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    fireEvent.click(screen.getByRole("button", { name: "Blue, dark" }));

    await waitFor(() => expect(lastRecipe()).toMatchObject({ primaryColor: "#1d4ed8", accentColor: "#143593" }));
    expect(screen.getByRole("button", { name: "Blue, dark" }).getAttribute("aria-pressed")).toBe("true");
  });

  it("uses the icon alone in icon-only style, in its brand color", async () => {
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    chooseTab("Icon only");
    expect(await screen.findByText("Choose an icon to use on its own.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Classic" })).toBeNull();
    const renderCalls = mocked.renderPreview.mock.calls.length;

    fireEvent.click(await screen.findByRole("button", { name: "autocad" }));

    await waitFor(() => {
      expect(lastRecipe()).toMatchObject({
        templateId: "none",
        emblem: { source: { kind: "library", collection: "simple-icons", name: "autocad" }, color: "#e51050", x: 500, y: 500, scale: 900 },
      });
    });
    expect(mocked.renderPreview.mock.calls.length).toBeGreaterThan(renderCalls);

    chooseTab("Folder + icon");
    await waitFor(() => expect(lastRecipe()).toMatchObject({ templateId: "classic", emblem: { color: "#ffffff", y: 610 } }));
  });

  it("searches the chosen icon set with the typed query", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "star" });
    expect(mocked.searchIcons).toHaveBeenLastCalledWith(null, "", 0, 54);

    fireEvent.change(screen.getByLabelText("Search icons"), { target: { value: "heart" } });
    await waitFor(() => expect(mocked.searchIcons).toHaveBeenLastCalledWith(null, "heart", 0, 54));

    chooseTab("Brands");
    await waitFor(() => expect(mocked.searchIcons).toHaveBeenLastCalledWith("simple-icons", "heart", 0, 54));

    fireEvent.click(screen.getByRole("button", { name: "Clear search" }));
    await waitFor(() => expect(mocked.searchIcons).toHaveBeenLastCalledWith("simple-icons", "", 0, 54));
  });

  it("keeps apply disabled until a folder is listed, then applies and reports", async () => {
    mocked.pickFolders.mockResolvedValue({ folders: [PHOTOS], rejected: ["Windows: system folders are not supported"] });
    mocked.applyRecipe.mockResolvedValue([{ id: 7, ok: true, message: "Icon applied." }]);
    render(<App />);
    await screen.findByAltText("Folder icon preview");

    const applyButton = screen.getByRole("button", { name: "Apply to 0 folders" });
    expect(applyButton.hasAttribute("disabled")).toBe(true);

    fireEvent.click(screen.getByRole("button", { name: "Add folders" }));
    expect(await screen.findByText("Photos")).toBeTruthy();
    expect(screen.getByText("Not added: Windows: system folders are not supported")).toBeTruthy();

    mocked.listFolders.mockResolvedValue([{ ...PHOTOS, customized: true }]);
    fireEvent.click(screen.getByRole("button", { name: "Apply to 1 folder" }));

    expect(await screen.findByText("Icon applied to 1 folder.")).toBeTruthy();
    expect(mocked.applyRecipe).toHaveBeenCalledWith(expect.objectContaining({ templateId: "classic" }), [7]);
    expect(await screen.findByText("FolderHue icon")).toBeTruthy();
    expect(screen.getByText("Icon applied.")).toBeTruthy();
  });

  it("shows per-folder failures and backend errors", async () => {
    mocked.listFolders.mockResolvedValue([PHOTOS]);
    mocked.undoFolders.mockResolvedValue([{ id: 7, ok: false, message: "The folder could not be changed." }]);
    render(<App />);
    expect(await screen.findByText("Photos")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Remove FolderHue icon" }));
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

    fireEvent.click(screen.getByRole("button", { name: "Import" }));

    expect(await screen.findByText("Selected: logo.svg")).toBeTruthy();
    expect(screen.getByText("This icon keeps its own colors.")).toBeTruthy();
    await waitFor(() => expect(lastRecipe()?.emblem?.source).toEqual({ kind: "custom", id: 3 }));
  });
});
