# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/designcraft that ADD Design was last taken from. The
weekly sync reads it, renames the newer upstream changes the same way and merges them, then moves
it forward.

## Renames

| Upstream | ADD Design |
|---|---|
| DesignCraft (display name) | ADD Design |
| `designcraft` (binaries, packages, paths, kebab ids) | `add-design` |
| `designcraft_` / `_designcraft` (Rust crate names, snake ids) | `add_design_` / `_add_design` |
| `DesignCraft<Name>`, `Designcraft<Name>`, `…::DesignCraft` (identifiers) | `AddDesign<Name>`, `…::AddDesign` |
| `designcraft<Name>` (camelCase ids) | `addDesign<Name>` |
| `DESIGNCRAFT` (environment variables) | `ADD_DESIGN` |
| `ai.storyteller.designcraft` (bundle and app id) | `com.addindividualsolutions.add-design` |
| storytold/designcraft, getartcraft.com/apps/designcraft | DanielPierre2023/add-design |
| storytold/craft-libs (Cargo.toml, Cargo.lock, `xtask/src/pdf_deps.rs`) | DanielPierre2023/craft-libs, same revision |
| `CARGO_BIN_EXE_designcraft` | `CARGO_BIN_EXE_add-design` (Cargo keeps the dash) |
| log targets `designcraft…` | `add_design…` (Rust module paths are snake case) |
| `Programs\ArtCraft\DesignCraft`, MSI suite folder `ArtCraft` | `Programs\ADD\ADD Design`, `ADD` |
| `Uninstall\Craft.designcraft`, Settings name suffix `(Craft Apps)` | `Uninstall\Craft.add-design`, `(ADD Apps)` (`packaging/windows/installer-ui.wxs`; upstream generates it with craft-installer) |
| "ArtCraft Launcher" | "ADD Launcher" |
| Manufacturer/vendor Learning Machines LLC | ADD Individual Solutions Ltd |

"a ADD" in English text becomes "an ADD"; in Hungarian "a ADD" becomes "az ADD". The WiX
UpgradeCode and component GUIDs are ADD Design's own and must never take upstream's values.

## Kept as upstream wrote them

Files and other programs depend on these, or they are defined in the shared craft-libs crates,
which are never renamed:

- the document format: extension `.designcraft` (any case), MIME `application/vnd.designcraft+zip`
  and `application/x-designcraft`, `{"format": "designcraft"}`, and every `"designcraft"` literal
  used as an extension or save format (`craft_designcraft_format::EXTENSION`);
- the crates `craft-designcraft-format` / `craft_designcraft_format`, `craft_file_formats::Format::DesignCraft`
  and `DesignCraftJson`, the functions `is_designcraft` and `starts_designcraft`;
- other storytold repositories (craft-fonts, egui and winit forks, photocraft-corpus, indd-utils,
  craft-contrib) and links to numbered upstream issues (`storytold/designcraft/issues/<n>`,
  `storytold/designcraft#<n>`), which exist only upstream;
- authorship: `contributors/`, ASSETS.md authors ("DesignCraft contributors", "@XusBadia"), the
  hyphenation patterns' header (`assets/hyphenation/en-us.pat` and its generator).

## Not taken from upstream

- The ArtCraft brand: `docs/brand/`, the ArtCraft mark in the About window and start screen, the
  Discord, getartcraft.com and other-ArtCraft-apps links (Help menu, title bar, About, start
  screen, CLI, MCP instructions, `app.links`, user docs, README) and their catalog rows.
- The calico-cat app icon: `assets/app-icon/` is the ADD mark (`packaging/icons.sh`).
  The macOS DMG background (`packaging/macos/dmg/background.svg`) shows the ADD icon and the title
  "ADD Design" in ADD colours; its `.tiff` and `.DS_Store` are regenerated with `generate.py`.
- Upstream's workflows, `.github/dependabot.yml`, the nightly-signing policy and public key
  (`.github/nightly-signing-policy.json`, `.github/nightly-linux-signing-key.asc`), their contract
  test `packaging/nightly-release-tests.py`, `docs/nightly-release-preparation.md`,
  `sonar-project.properties` and `assets/app-icon/nightly-provenance.json`. CI is
  `.github/workflows/build.yml`.
- LICENSE-MIT, NOTICE, README.md, AGENTS.md's "This repository" section and ASSETS.md carry ADD's
  own text: merge upstream changes into them by hand.

## Romanian

ADD Design adds a Romanian interface (`crates/ui-egui/src/i18n/ro.rs`). New upstream interface
strings need Romanian rows there too.
