import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App";
import { getAppInfo, normalizeRecipe, type RecipeInput, type StyleRecipe } from "./ipc";

// The backend is mocked: these tests cover UI behavior only, never Rust
// validation or anything about Windows Explorer.
vi.mock("./ipc", async (importOriginal) => {
  const original = await importOriginal<typeof import("./ipc")>();
  return {
    ...original,
    getAppInfo: vi.fn(),
    normalizeRecipe: vi.fn(),
  };
});

function echoRecipe(input: RecipeInput): Promise<StyleRecipe> {
  return Promise.resolve({ ...input, primaryColor: input.primaryColor.toLowerCase() });
}

describe("App", () => {
  beforeEach(() => {
    vi.mocked(getAppInfo).mockResolvedValue({ name: "FoldRune", version: "0.0.1" });
    vi.mocked(normalizeRecipe).mockImplementation(echoRecipe);
  });

  afterEach(() => {
    cleanup();
    vi.resetAllMocks();
  });

  it("shows the placeholder preview with backend-normalized colors", async () => {
    render(<App />);

    const preview = await screen.findByRole("img");
    expect(preview.getAttribute("aria-label")).toContain("#10b981");
    expect(await screen.findByText("v0.0.1")).toBeTruthy();
  });

  it("sends edited colors to the backend", async () => {
    render(<App />);
    await screen.findByRole("img");

    fireEvent.change(screen.getByLabelText("Primary color"), { target: { value: "#FF0000" } });

    expect(await screen.findByText("#ff0000 / #047857")).toBeTruthy();
    expect(vi.mocked(normalizeRecipe)).toHaveBeenLastCalledWith({
      schemaVersion: 1,
      templateId: "classic",
      primaryColor: "#FF0000",
      accentColor: "#047857",
    });
  });

  it("shows the backend error and keeps the last valid preview", async () => {
    render(<App />);
    await screen.findByRole("img");

    vi.mocked(normalizeRecipe).mockRejectedValue({
      code: "invalid_color",
      message: "invalid color; expected #RGB or #RRGGBB",
    });
    fireEvent.change(screen.getByLabelText("Primary color"), { target: { value: "#zz" } });

    expect(await screen.findByText("invalid color; expected #RGB or #RRGGBB")).toBeTruthy();
    expect(screen.getByRole("img").getAttribute("aria-label")).toContain("#10b981");
  });

  it("ignores a stale response that arrives after a newer one", async () => {
    let resolveStale: (recipe: StyleRecipe) => void = () => undefined;
    const staleResponse = new Promise<StyleRecipe>((resolve) => {
      resolveStale = resolve;
    });

    render(<App />);
    await screen.findByRole("img");

    vi.mocked(normalizeRecipe).mockReturnValueOnce(staleResponse);
    fireEvent.change(screen.getByLabelText("Primary color"), { target: { value: "#111111" } });
    fireEvent.change(screen.getByLabelText("Primary color"), { target: { value: "#222222" } });
    expect(await screen.findByText("#222222 / #047857")).toBeTruthy();

    resolveStale({
      schemaVersion: 1,
      templateId: "classic",
      primaryColor: "#111111",
      accentColor: "#047857",
    });
    await Promise.resolve();

    expect(screen.getByText("#222222 / #047857")).toBeTruthy();
  });
});
