import { describe, expect, it } from "vitest";
import { accountText, otherProviders, outOfTokens, parseProvider } from "./ai";

describe("parseProvider", () => {
  it("defaults to Claude Code", () => {
    expect(parseProvider(null)).toBe("claude");
    expect(parseProvider("something")).toBe("claude");
    expect(parseProvider("copilot")).toBe("copilot");
    expect(parseProvider("codex")).toBe("codex");
  });
});

describe("otherProviders", () => {
  it("lists the providers to switch to, in Settings order", () => {
    expect(otherProviders("claude")).toEqual(["copilot", "codex"]);
    expect(otherProviders("copilot")).toEqual(["claude", "codex"]);
    expect(otherProviders("codex")).toEqual(["claude", "copilot"]);
  });
});

describe("outOfTokens", () => {
  it("reads the provider from an out-of-tokens error", () => {
    expect(
      outOfTokens("out of tokens (claude): Claude Code is out of tokens or hit its usage limit."),
    ).toBe("claude");
    expect(outOfTokens("out of tokens (copilot): Copilot CLI is out of tokens")).toBe("copilot");
    expect(outOfTokens("out of tokens (codex): Codex CLI is out of tokens")).toBe("codex");
  });

  it("ignores other errors", () => {
    expect(outOfTokens("network error: Claude Code failed: rate limit")).toBeNull();
    expect(outOfTokens("network error: Copilot CLI is not installed.")).toBeNull();
  });
});

describe("accountText", () => {
  const base = {
    provider: "claude" as const,
    providerName: "Claude Code",
    org: "",
    plan: "",
    model: "",
  };
  it("names the provider and account", () => {
    expect(accountText({ ...base, email: "a@b.com", org: "Acme", plan: "max" })).toBe(
      "Signed in to Claude Code as a@b.com (Acme, max).",
    );
    expect(
      accountText({ ...base, provider: "copilot", providerName: "Copilot CLI", email: "octocat" }),
    ).toBe("Signed in to Copilot CLI as octocat.");
  });

  it("names the Copilot model", () => {
    const copilot = { ...base, provider: "copilot" as const, providerName: "Copilot CLI" };
    expect(accountText({ ...copilot, email: "octocat", model: "claude-sonnet-5.5" })).toBe(
      "Signed in to Copilot CLI as octocat. Model: claude-sonnet-5.5.",
    );
    expect(accountText({ ...copilot, email: "", model: "gpt-6.2-sol" })).toBe(
      "Using Copilot CLI. Its account name could not be read. Model: gpt-6.2-sol.",
    );
  });

  it("shows how Codex is signed in", () => {
    expect(
      accountText({
        ...base,
        provider: "codex",
        providerName: "Codex CLI",
        email: "",
        plan: "ChatGPT",
      }),
    ).toBe("Signed in to Codex CLI with ChatGPT.");
  });

  it("still names the provider when the account is unknown", () => {
    expect(accountText({ ...base, email: "" })).toBe(
      "Using Claude Code. Its account name could not be read.",
    );
  });
});
