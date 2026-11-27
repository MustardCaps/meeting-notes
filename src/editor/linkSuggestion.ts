import { Extension, type Editor } from "@tiptap/core";
import Suggestion, { type SuggestionProps } from "@tiptap/suggestion";
import { useAppStore } from "../store/appStore";
import type { LinkTargetType } from "./noteLinkNode";

export interface LinkTarget {
  targetType: LinkTargetType;
  targetId: string;
  label: string;
}

/** Notes and meetings whose title matches the typed text. The current note is excluded. */
export function findLinkTargets(query: string, excludeNoteId: string | null): LinkTarget[] {
  const { notes, meetings } = useAppStore.getState();
  const q = query.trim().toLowerCase();
  const matches = (title: string) => !q || title.toLowerCase().includes(q);

  const out: LinkTarget[] = [];
  for (const m of meetings) {
    if (matches(m.title)) out.push({ targetType: "meeting", targetId: m.id, label: m.title });
  }
  for (const n of notes) {
    if (n.id !== excludeNoteId && matches(n.title)) {
      out.push({ targetType: "note", targetId: n.id, label: n.title });
    }
  }
  return out.slice(0, 8);
}

/** Small DOM popup, kept outside React so it can sit inside ProseMirror's update cycle. */
function createMenu() {
  let el: HTMLDivElement | null = null;
  let items: LinkTarget[] = [];
  let selected = 0;
  let pick: (item: LinkTarget) => void = () => undefined;

  const draw = () => {
    if (!el) return;
    el.replaceChildren();
    if (items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "link-menu-empty";
      empty.textContent = "No matching notes or meetings";
      el.appendChild(empty);
      return;
    }
    items.forEach((item, i) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = i === selected ? "link-menu-item is-selected" : "link-menu-item";
      const kind = document.createElement("span");
      kind.className = "link-menu-kind";
      kind.textContent = item.targetType;
      btn.append(item.label, " ", kind);
      btn.addEventListener("mousedown", (e) => {
        e.preventDefault();
        pick(item);
      });
      el?.appendChild(btn);
    });
  };

  const update = (props: SuggestionProps<LinkTarget, LinkTarget>) => {
    items = props.items;
    pick = props.command;
    selected = Math.min(selected, Math.max(items.length - 1, 0));
    const rect = props.clientRect?.();
    if (el && rect) {
      el.style.left = `${rect.left}px`;
      el.style.top = `${rect.bottom + 6}px`;
    }
    draw();
  };

  return {
    onStart: (props: SuggestionProps<LinkTarget, LinkTarget>) => {
      el = document.createElement("div");
      el.className = "link-menu";
      document.body.appendChild(el);
      selected = 0;
      update(props);
    },
    onUpdate: (props: SuggestionProps<LinkTarget, LinkTarget>) => update(props),
    onKeyDown: ({ event }: { event: KeyboardEvent }) => {
      if (event.key === "ArrowDown") {
        selected = (selected + 1) % Math.max(items.length, 1);
        draw();
        return true;
      }
      if (event.key === "ArrowUp") {
        selected = (selected - 1 + Math.max(items.length, 1)) % Math.max(items.length, 1);
        draw();
        return true;
      }
      if (event.key === "Enter" && items[selected]) {
        pick(items[selected]);
        return true;
      }
      return false;
    },
    onExit: () => {
      el?.remove();
      el = null;
    },
  };
}

/** Typing `[[` opens a menu of notes and meetings; choosing one inserts a noteLink node. */
export function createLinkSuggestion(currentNoteId: string | null) {
  return Extension.create({
    name: "noteLinkSuggestion",
    addProseMirrorPlugins() {
      return [
        Suggestion<LinkTarget, LinkTarget>({
          editor: this.editor as Editor,
          char: "[[",
          allowSpaces: true,
          items: ({ query }) => findLinkTargets(query, currentNoteId),
          command: ({ editor, range, props }) => {
            editor
              .chain()
              .focus()
              .insertContentAt(range, [
                { type: "noteLink", attrs: { ...props } },
                { type: "text", text: " " },
              ])
              .run();
          },
          render: createMenu,
        }),
      ];
    },
  });
}
