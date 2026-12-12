// @vitest-environment jsdom
import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock("../services/api", () => ({
  api: {
    listModels: () =>
      Promise.resolve([
        { name: "base.en", label: "Base (English)", approxMb: 142, installed: false },
        { name: "small.en", label: "Small (English)", approxMb: 466, installed: true },
      ]),
    getSetting: () => Promise.resolve("small.en"),
    setSetting: () => Promise.resolve(),
    downloadModel: () => Promise.resolve(),
  },
}));

import { AudioModels } from "./AudioModels";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe("AudioModels", () => {
  let root: ReturnType<typeof createRoot> | null = null;
  afterEach(() => {
    act(() => root?.unmount());
    document.body.innerHTML = "";
  });

  it("lists the models with a Download button when Settings opens", async () => {
    const box = document.createElement("div");
    document.body.appendChild(box);
    root = createRoot(box);
    await act(async () => root!.render(createElement(AudioModels)));

    expect(box.textContent).toContain("Base (English)");
    expect(box.querySelector("button")?.textContent).toBe("Download");
    expect(box.textContent).toContain("Installed");
    const radios = box.querySelectorAll<HTMLInputElement>('input[type="radio"]');
    expect(radios[1].checked).toBe(true);
  });
});
