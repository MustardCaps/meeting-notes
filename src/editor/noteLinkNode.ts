import { Node, mergeAttributes } from "@tiptap/core";

export type LinkTargetType = "note" | "meeting";

/**
 * An inline `[[...]]` reference to a note or meeting. Stored in HTML as
 * `<span data-link-type="..." data-link-id="...">label</span>`, which the Rust side reads
 * (storage/links.rs) to keep the `links` table in sync.
 */
export const NoteLink = Node.create({
  name: "noteLink",
  group: "inline",
  inline: true,
  atom: true,
  selectable: true,

  addAttributes() {
    return {
      targetType: {
        default: "note",
        parseHTML: (el) => el.getAttribute("data-link-type") ?? "note",
      },
      targetId: {
        default: "",
        parseHTML: (el) => el.getAttribute("data-link-id") ?? "",
      },
      label: {
        default: "",
        parseHTML: (el) => el.textContent ?? "",
      },
    };
  },

  parseHTML() {
    return [{ tag: "span[data-link-type][data-link-id]" }];
  },

  renderHTML({ node, HTMLAttributes }) {
    return [
      "span",
      mergeAttributes(HTMLAttributes, {
        class: "note-link",
        "data-link-type": node.attrs.targetType,
        "data-link-id": node.attrs.targetId,
      }),
      node.attrs.label,
    ];
  },
});
