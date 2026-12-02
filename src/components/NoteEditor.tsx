import { useEffect, useMemo, useRef, useState } from "react";
import { useEditor, useEditorState, EditorContent, type Editor } from "@tiptap/react";
import { buildExtensions } from "../editor/extensions";
import { api } from "../services/api";
import type { LinkTargetType } from "../editor/noteLinkNode";
import { looksLikeMarkdown, markdownToHtml } from "../editor/markdownPaste";

interface NoteEditorProps {
  initialHtml: string;
  dataRoot: string;
  /** Null for a note that has not been saved yet. */
  noteId: string | null;
  onChange: (html: string) => void;
  /** Saves the pasted image and returns its relative path. Throws on failure. */
  onImagePaste: (file: File) => Promise<string>;
  onOpenLink: (type: LinkTargetType, id: string) => void;
  onError: (message: string) => void;
}

const btn = "rounded px-2 py-1 text-sm text-slate-700 hover:bg-slate-100 disabled:opacity-40";
const btnOn = "bg-slate-200 font-medium text-slate-900";

export function NoteEditor({
  initialHtml,
  dataRoot,
  noteId,
  onChange,
  onImagePaste,
  onOpenLink,
  onError,
}: NoteEditorProps) {
  const [linkOpen, setLinkOpen] = useState(false);
  const [linkUrl, setLinkUrl] = useState("");

  // Callbacks change every render; the editor reads them through this ref so it never goes stale.
  const latest = useRef({ onChange, onImagePaste, onOpenLink, onError });
  useEffect(() => {
    latest.current = { onChange, onImagePaste, onOpenLink, onError };
  });

  const extensions = useMemo(
    () =>
      buildExtensions({
        dataRoot,
        currentNoteId: noteId,
        placeholder: "Start typing. Type [[ to link a note or meeting.",
      }),
    [dataRoot, noteId],
  );

  const editorRef = useRef<Editor | null>(null);

  const editor = useEditor(
    {
      extensions,
      content: initialHtml,
      immediatelyRender: false,
      editorProps: {
        attributes: {
          class: "note-editor prose prose-slate max-w-none",
          spellcheck: "true",
        },
        handlePaste: (_view, event) => {
          const file = Array.from(event.clipboardData?.files ?? []).find((f) =>
            f.type.startsWith("image/"),
          );
          if (!file) {
            // Markdown pasted as text becomes formatted text, unless the cursor is in a code block.
            const plain = event.clipboardData?.getData("text/plain") ?? "";
            const editor = editorRef.current;
            if (!plain || !looksLikeMarkdown(plain) || !editor || editor.isActive("codeBlock")) {
              return false;
            }
            event.preventDefault();
            editor.commands.insertContent(markdownToHtml(plain));
            return true;
          }
          event.preventDefault();
          const { onImagePaste: upload, onError: fail } = latest.current;
          void upload(file)
            .then((relativePath) => {
              editorRef.current
                ?.chain()
                .focus()
                .setImage({ src: relativePath, alt: file.name })
                .run();
            })
            .catch((e: unknown) => fail(String(e)));
          return true;
        },
        handleClick: (_view, _pos, event) => {
          const target = event.target as HTMLElement | null;
          const link = target?.closest?.("span[data-link-id]");
          if (!link) return false;
          const type = link.getAttribute("data-link-type") === "meeting" ? "meeting" : "note";
          const id = link.getAttribute("data-link-id");
          if (!id) return false;
          latest.current.onOpenLink(type, id);
          return true;
        },
      },
      onUpdate: ({ editor: e }) => latest.current.onChange(e.getHTML()),
    },
    [extensions],
  );

  useEffect(() => {
    editorRef.current = editor;
  });

  const active = useEditorState({
    editor,
    selector: ({ editor: e }) => ({
      bold: e?.isActive("bold") ?? false,
      italic: e?.isActive("italic") ?? false,
      underline: e?.isActive("underline") ?? false,
      heading: e?.isActive("heading", { level: 2 }) ?? false,
      bullet: e?.isActive("bulletList") ?? false,
      ordered: e?.isActive("orderedList") ?? false,
      link: e?.isActive("link") ?? false,
    }),
  });

  const applyLink = () => {
    const url = linkUrl.trim();
    if (!url) {
      editor?.chain().focus().unsetLink().run();
    } else if (/^(https?:\/\/|mailto:)/i.test(url)) {
      editor?.chain().focus().extendMarkRange("link").setLink({ href: url }).run();
    } else {
      onError("Links must start with http://, https://, or mailto:");
      return;
    }
    setLinkOpen(false);
    setLinkUrl("");
  };

  // Dictation: press Dictate, speak, press Stop. The words are transcribed on this Mac and
  // inserted at the cursor.
  const [dictation, setDictation] = useState<"idle" | "listening" | "working">("idle");
  const [dictationError, setDictationError] = useState<string | null>(null);

  const toggleDictation = async () => {
    setDictationError(null);
    if (dictation === "idle") {
      try {
        await api.startDictation();
        setDictation("listening");
      } catch (e) {
        setDictationError(String(e));
      }
      return;
    }
    if (dictation !== "listening") return;
    setDictation("working");
    try {
      const text = await api.stopDictation();
      if (text) editor?.chain().focus().insertContent(`${text} `).run();
      else setDictationError("No words were heard. Try again, closer to the microphone.");
    } catch (e) {
      setDictationError(String(e));
    } finally {
      setDictation("idle");
    }
  };

  return (
    <div className="flex flex-col gap-2">
      {/* Toolbar, dictation error, and link box stay pinned at the top of the page's scroll area
          on long notes. bg-white follows the theme; -mt-2 pt-2 adds room only once pinned. */}
      <div className="sticky top-0 z-10 -mt-2 flex flex-col gap-2 bg-white pt-2">
        <div
          className="flex flex-wrap items-center gap-1 border-b border-slate-200 pb-2"
          role="toolbar"
        >
          <button
            type="button"
            className={`${btn} ${active?.heading ? btnOn : ""}`}
            onClick={() => editor?.chain().focus().toggleHeading({ level: 2 }).run()}
          >
            H2
          </button>
          <button
            type="button"
            className={`${btn} font-bold ${active?.bold ? btnOn : ""}`}
            onClick={() => editor?.chain().focus().toggleBold().run()}
          >
            B
          </button>
          <button
            type="button"
            className={`${btn} italic ${active?.italic ? btnOn : ""}`}
            onClick={() => editor?.chain().focus().toggleItalic().run()}
          >
            I
          </button>
          <button
            type="button"
            className={`${btn} underline ${active?.underline ? btnOn : ""}`}
            onClick={() => editor?.chain().focus().toggleUnderline().run()}
          >
            U
          </button>
          <button
            type="button"
            className={`${btn} ${active?.bullet ? btnOn : ""}`}
            onClick={() => editor?.chain().focus().toggleBulletList().run()}
          >
            • List
          </button>
          <button
            type="button"
            className={`${btn} ${active?.ordered ? btnOn : ""}`}
            onClick={() => editor?.chain().focus().toggleOrderedList().run()}
          >
            1. List
          </button>
          <button
            type="button"
            className={btn}
            onClick={() =>
              editor?.chain().focus().insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run()
            }
          >
            Table
          </button>
          <button
            type="button"
            className={`${btn} ${active?.link ? btnOn : ""}`}
            onClick={() => setLinkOpen((v) => !v)}
          >
            Link
          </button>
          <button
            type="button"
            className={`${btn} flex items-center gap-1.5 ${dictation === "listening" ? btnOn : ""}`}
            onClick={() => void toggleDictation()}
            disabled={dictation === "working"}
            aria-label={dictation === "listening" ? "Stop dictation" : "Dictate"}
          >
            <svg
              aria-hidden="true"
              width="14"
              height="14"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <rect x="9" y="3" width="6" height="11" rx="3" />
              <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
            </svg>
            {dictation === "idle" ? "Dictate" : dictation === "listening" ? "Stop" : "Working…"}
          </button>
          <span className="ml-auto text-xs text-slate-400">Paste a screenshot to add an image</span>
        </div>
        {dictationError && <p className="text-xs text-red-600">{dictationError}</p>}

        {linkOpen && (
          <form
            className="flex items-center gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              applyLink();
            }}
          >
            <input
              autoFocus
              value={linkUrl}
              onChange={(e) => setLinkUrl(e.target.value)}
              placeholder="https://… (leave empty to remove link)"
              className="flex-1 rounded-md border border-slate-300 px-2 py-1 text-sm"
            />
            <button type="submit" className={btn}>
              Apply
            </button>
            <button type="button" className={btn} onClick={() => setLinkOpen(false)}>
              Cancel
            </button>
          </form>
        )}
      </div>

      {/* Clicking anywhere in the body area focuses the editor, so the empty space below the text is usable. */}
      <div
        className="min-h-[60vh] cursor-text"
        onMouseDown={(e) => {
          if (e.target === e.currentTarget) editor?.commands.focus("end");
        }}
      >
        <EditorContent editor={editor} />
      </div>
    </div>
  );
}
