# Bundled fonts

These are the drawing fonts used by Excalidraw. Except for the replacement described below, they are copied from
`node_modules/@excalidraw/excalidraw/dist/prod/fonts` (version 0.18.1), served from the app so
drawings work offline (`EXCALIDRAW_ASSET_PATH` in `src/main.tsx`). The Excalidraw package is MIT
but ships no font licenses, so each folder here holds the license of its font. Licenses checked
2026-11-27 against the font metadata and the upstream projects.

| Folder | Font | License | Source |
| --- | --- | --- | --- |
| Assistant | Assistant | OFL 1.1 (`OFL.txt`) | https://github.com/hafontia/Assistant |
| Cascadia | Cascadia Code | OFL 1.1 (`OFL.txt`) | https://github.com/microsoft/cascadia-code |
| ComicShanns | Comic Shanns Mono 1.3.0 | MIT (`LICENSE.txt`, from the font's own metadata) | https://github.com/jesusmgg/comic-shanns-mono |
| Excalifont | Excalifont 1.000 | OFL 1.1 (`OFL.txt`) | https://plus.excalidraw.com/excalifont |
| Liberation | Meeting Notes Drawing Sans (from Liberation Sans 2.1.5) | OFL 1.1 (`OFL.txt`) | https://github.com/liberationfonts/liberation-fonts/releases/tag/2.1.5 |
| Lilita | Lilita One | OFL 1.1 (`OFL.txt`) | https://github.com/google/fonts/tree/main/ofl/lilitaone |
| Nunito | Nunito | OFL 1.1 (`OFL.txt`) | https://github.com/googlefonts/nunito |
| Virgil | Virgil | OFL 1.1 (`OFL.md`) | https://github.com/excalidraw/virgil |
| Xiaolai | LXGW Xiaolai (小赖字体) | OFL 1.1 (`OFL.txt`) | https://github.com/lxgw/kose-font |

Excalifont: the font file says "All rights reserved", but Excalidraw publishes it under OFL 1.1.
There is no upstream license file, so `OFL.txt` is the standard OFL text with the font's
copyright line.

The legacy drawing font uses the regular face from the upstream Liberation Fonts 2.1.5 TTF
release. It was converted to WOFF2 with FontTools and its internal family and face names were
changed to respect the upstream reserved font name. The asset path is the one Excalidraw requests
for older drawings.
