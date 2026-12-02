# ADD Design app icon

The ADD brand mark for ADD Design, made by ADD Individual Solutions Ltd: the letters "ADD" in white
over a gold bar, on a rounded navy tile, in the ADD brand colours (navy `#0504AA`, gold `#E8A731`
fading to `#C48A18`), with the app's own label, **DESIGN**, in gold capitals under the bar so the
ADD apps can be told apart in ADD Launcher. Every ADD app uses the same mark with its own label. It
replaces DesignCraft's calico-cat icon, which is not part of this fork.

The letters ("ADD" and the label) are outlines of glyphs from **Fraunces** ExtraBold (800),
converted to paths so no font is embedded or needed at runtime. Fraunces is Copyright 2020 The
Fraunces Project Authors (github.com/undercasetype/Fraunces) and licensed under the SIL Open Font
License 1.1, which allows its glyphs to be used in artwork such as logos and icons. The icon itself
is covered by the repository's MIT OR Apache-2.0 license; the ADD name and mark are ADD Individual
Solutions Ltd's.

## Label

The label is drawn from Fraunces ExtraBold outlines (overlaps removed with fontTools), cap height
46 units, letter spacing 0.14 em, baseline at y = 374, fill `#E8A731`, centred on the glyphs'
advance widths. A label whose advance width is over 300 units is scaled down to 300; DESIGN is
(scale 0.943). The mark ("ADD" and the bar) is moved up 44 units so the whole group stays centred
on the tile. At 16–24 px a label is unreadable, so those sizes use the plain mark. The 128 px render
is pixel-identical to ADD Launcher's copy (`crates/core/assets/app-icons/add-design.png` in
DanielPierre2023/craft-launcher).

## Files

- `add-design.svg`: the master SVG with the DESIGN label (512 grid, corner radius 110), also the
  hicolor scalable icon.
- `add-design-small.svg`: the plain ADD mark without a label, rendered for the 16–24 px sizes and
  drawn in the app's About window and start screen.
- `add-design-1024.png`, `add-design.ico` (16–256 px), `add-design.icns`: renders for the platforms.
- `add-design-macos-512.png`: the runtime macOS Dock icon, on Apple's icon grid (tile body 824 of
  1024 px).
- `hicolor/<size>/apps/com.addindividualsolutions.add-design.png`: Linux theme icons, 16–512 px;
  the 256 px one is also the runtime window icon on Windows and Linux.
- `add-design-nightly.png` (256 px), `add-design-nightly-1024.png`, `add-design-nightly.ico`,
  `add-design-nightly.icns`: the Nightly channel's variant, the same mark on a darker navy tile
  (`#02015C`).

All renders come from the two SVGs (`packaging/icons.sh`, rendered with librsvg's `rsvg-convert`).
