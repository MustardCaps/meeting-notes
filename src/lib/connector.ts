// Setup text for the read-only connector (MCP server). The app's own program runs it with `mcp`.

export const CONNECTOR_NAME = "meeting-notes";

/** Quotes a path for zsh/bash so spaces and quotes are safe. */
export function shellQuote(value: string): string {
  return `'${value.replace(/'/g, `'\\''`)}'`;
}

export function claudeCodeAddCommand(exe: string): string {
  return `claude mcp add --scope user ${CONNECTOR_NAME} -- ${shellQuote(exe)} mcp`;
}

export function claudeCodeRemoveCommand(): string {
  return `claude mcp remove --scope user ${CONNECTOR_NAME}`;
}

export function copilotAddCommand(exe: string): string {
  return `copilot mcp add ${CONNECTOR_NAME} -- ${shellQuote(exe)} mcp`;
}

export function copilotRemoveCommand(): string {
  return `copilot mcp remove ${CONNECTOR_NAME}`;
}

export function codexAddCommand(exe: string): string {
  return `codex mcp add ${CONNECTOR_NAME} -- ${shellQuote(exe)} mcp`;
}

export function codexRemoveCommand(): string {
  return `codex mcp remove ${CONNECTOR_NAME}`;
}

/** The entry for Claude Desktop's claude_desktop_config.json. */
export function claudeDesktopConfig(exe: string): string {
  return JSON.stringify(
    { mcpServers: { [CONNECTOR_NAME]: { command: exe, args: ["mcp"] } } },
    null,
    2,
  );
}

/** True when this is a development build, not the app installed by build-local.sh. */
export function isDevBuild(exe: string): boolean {
  return exe.includes("/target/debug/") || exe.includes("/target/release/");
}
