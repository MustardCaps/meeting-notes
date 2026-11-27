import StarterKit from "@tiptap/starter-kit";
import Underline from "@tiptap/extension-underline";
import Link from "@tiptap/extension-link";
import { Table, TableCell, TableHeader, TableRow } from "@tiptap/extension-table";
import Placeholder from "@tiptap/extension-placeholder";
import { createNoteImage } from "./imageNode";
import { NoteLink } from "./noteLinkNode";
import { createLinkSuggestion } from "./linkSuggestion";

export interface EditorExtensionOptions {
  dataRoot: string;
  currentNoteId: string | null;
  placeholder: string;
}

/** Everything the note editor supports. Keep this the only place extensions are listed. */
export function buildExtensions({ dataRoot, currentNoteId, placeholder }: EditorExtensionOptions) {
  return [
    StarterKit.configure({ link: false, underline: false }),
    Underline,
    Link.configure({
      openOnClick: false,
      autolink: false,
      protocols: ["http", "https", "mailto"],
    }),
    Table.configure({ resizable: false }),
    TableRow,
    TableHeader,
    TableCell,
    createNoteImage(dataRoot),
    Placeholder.configure({ placeholder }),
    NoteLink,
    createLinkSuggestion(currentNoteId),
  ];
}
