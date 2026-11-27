import Image from "@tiptap/extension-image";
import { convertFileSrc } from "@tauri-apps/api/core";

/**
 * Stored HTML keeps image paths relative to the app data dir (`attachments/<file>`), so the
 * database stays valid if the data dir moves. The editor shows them through Tauri's asset protocol.
 */
export function resolveImageSrc(dataRoot: string, src: string): string {
  if (!src) return "";
  if (/^(https?:|data:|blob:|asset:)/i.test(src)) return src;
  return convertFileSrc(`${dataRoot}/${src}`);
}

export function createNoteImage(dataRoot: string) {
  return Image.extend({
    addNodeView() {
      return ({ node }) => {
        const img = document.createElement("img");
        img.className = "note-image";
        img.alt = (node.attrs.alt as string | null) ?? "";
        img.src = resolveImageSrc(dataRoot, (node.attrs.src as string | null) ?? "");
        return {
          dom: img,
          update(updated) {
            if (updated.type !== node.type) return false;
            img.src = resolveImageSrc(dataRoot, (updated.attrs.src as string | null) ?? "");
            img.alt = (updated.attrs.alt as string | null) ?? "";
            return true;
          },
        };
      };
    },
  });
}
