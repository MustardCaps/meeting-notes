import { beforeEach, describe, expect, it, vi } from "vitest";

const ask = vi.fn();
vi.mock("@tauri-apps/plugin-dialog", () => ({ ask: (...args: unknown[]) => ask(...args) }));

import { confirmBulk } from "./bulk";

describe("confirmBulk", () => {
  beforeEach(() => ask.mockReset());

  it("waits for the answer and returns false on Cancel", async () => {
    ask.mockResolvedValue(false);
    await expect(confirmBulk(2, "note", "Delete")).resolves.toBe(false);
    expect(ask).toHaveBeenCalledWith(
      "This can't be undone.",
      expect.objectContaining({ title: "Delete 2 notes?", okLabel: "Delete" }),
    );
  });

  it("returns true on Delete", async () => {
    ask.mockResolvedValue(true);
    await expect(confirmBulk(1, "task", "Delete")).resolves.toBe(true);
    expect(ask).toHaveBeenCalledWith(
      "This can't be undone.",
      expect.objectContaining({ title: "Delete 1 task?" }),
    );
  });
});
