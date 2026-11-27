// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { Editor } from "@tiptap/core";
import StarterKit from "@tiptap/starter-kit";
import { NoteLink } from "./noteLinkNode";

function makeEditor(content: string) {
  return new Editor({
    element: document.createElement("div"),
    extensions: [StarterKit.configure({ link: false, underline: false }), NoteLink],
    content,
  });
}

describe("noteLink node", () => {
  it("round-trips an inline reference through HTML", () => {
    const html =
      '<p>See <span class="note-link" data-link-type="meeting" data-link-id="m-1">Standup</span> today</p>';
    const editor = makeEditor(html);
    const out = editor.getHTML();
    expect(out).toContain('data-link-type="meeting"');
    expect(out).toContain('data-link-id="m-1"');
    expect(out).toContain(">Standup</span>");
    editor.destroy();
  });

  it("reads the label and target from a parsed document", () => {
    const editor = makeEditor('<p><span data-link-type="note" data-link-id="n-9">Plan</span></p>');
    let found: Record<string, unknown> | null = null;
    editor.state.doc.descendants((node) => {
      if (node.type.name === "noteLink") found = node.attrs;
    });
    expect(found).toEqual({ targetType: "note", targetId: "n-9", label: "Plan" });
    editor.destroy();
  });
});
