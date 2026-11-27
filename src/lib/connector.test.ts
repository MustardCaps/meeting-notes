import { describe, expect, it } from "vitest";
import {
  claudeCodeAddCommand,
  claudeDesktopConfig,
  codexAddCommand,
  codexRemoveCommand,
  copilotAddCommand,
  isDevBuild,
  shellQuote,
} from "./connector";

const exe = "/Users/me/Applications/meeting-notes.app/Contents/MacOS/meeting-notes";

describe("connector setup text", () => {
  it("quotes paths with spaces and quotes", () => {
    expect(shellQuote("/a b/it's")).toBe(`'/a b/it'\\''s'`);
  });

  it("builds the CLI commands", () => {
    expect(claudeCodeAddCommand(exe)).toBe(
      `claude mcp add --scope user meeting-notes -- '${exe}' mcp`,
    );
    expect(copilotAddCommand(exe)).toBe(`copilot mcp add meeting-notes -- '${exe}' mcp`);
    expect(codexAddCommand(exe)).toBe(`codex mcp add meeting-notes -- '${exe}' mcp`);
    expect(codexRemoveCommand()).toBe("codex mcp remove meeting-notes");
  });

  it("builds the Claude Desktop config", () => {
    expect(JSON.parse(claudeDesktopConfig(exe))).toEqual({
      mcpServers: { "meeting-notes": { command: exe, args: ["mcp"] } },
    });
  });

  it("spots development builds", () => {
    expect(isDevBuild(exe)).toBe(false);
    expect(isDevBuild("/x/src-tauri/target/debug/meeting-notes")).toBe(true);
  });
});
