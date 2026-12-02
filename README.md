<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/com.addindividualsolutions.add-design.png" width="128" height="128" alt="ADD Design icon: the ADD mark with the DESIGN label">
</p>

<h1 align="center">ADD Design</h1>

<p align="center">
  <b>Page layout and publishing; an open-source, modern desktop publishing and page layout studio, built in pure Rust.</b><br>
  A fast, open-source desktop publishing and page layout workflow. The source runs natively on
  macOS, Windows and Linux, and in the browser via WebAssembly; ADD Design's releases are built for Windows.
</p>

<p align="center">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-0504AA?style=flat-square">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-E8A731?style=flat-square">
  <img alt="Agent-drivable over MCP" src="https://img.shields.io/badge/agents-MCP-0504AA?style=flat-square">
  <img alt="No account, no telemetry" src="https://img.shields.io/badge/no%20account-no%20telemetry-E8A731?style=flat-square">
  <br>
  <a href="https://github.com/DanielPierre2023/add-design/actions/workflows/build.yml"><img alt="Build" src="https://github.com/DanielPierre2023/add-design/actions/workflows/build.yml/badge.svg"></a>
</p>

<p align="center">
  <a href="https://github.com/DanielPierre2023/add-design/releases/latest"><b>Download</b></a> ·
  <a href="https://github.com/DanielPierre2023/add-design/issues">Report a problem</a> ·
  <a href="https://github.com/DanielPierre2023/add-design">Source</a>
</p>

> **ADD Design is ADD Individual Solutions Ltd's modified version of
> [DesignCraft](https://github.com/storytold/designcraft)** by the ArtCraft Team, under the same MIT
> OR Apache-2.0 licence. It renames the product to ADD Design, uses the ADD brand mark as its icon,
> removes the ArtCraft brand and community links, adds a Romanian interface translation and builds
> its Windows release with its own workflow. It is not made or endorsed by the ArtCraft Team.
> Details are in [NOTICE](NOTICE).

<br>

<p align="center">
  <img src="docs/images/ui-spread.png" alt="The app showing a magazine spread: a threaded three-column story is selected with its in/out ports and thread line, the Control panel shows its position in picas and the Properties panel its text frame options" width="100%">
  <br><sub><b>Quarterly, Spring Issue</b>: threaded three-column body text, a wrapped pull quote and parent-page folios, all set by the app's own paragraph composer. The screenshot was taken of DesignCraft, before the rename.</sub>
</p>

<p align="center">
  <a href="#help-and-feedback">Help and feedback</a> ·
  <a href="#the-sample-magazine">The sample magazine</a> ·
  <a href="#why-add-design">Why ADD Design</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#web">Web</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#license-and-credits">License and credits</a>
</p>

## Help and feedback

- **Report a problem or ask for a feature:** [github.com/DanielPierre2023/add-design/issues](https://github.com/DanielPierre2023/add-design/issues). The app has a Feedback button in its title bar, and Help › Report an Issue… opens the same page.
- **Source:** [github.com/DanielPierre2023/add-design](https://github.com/DanielPierre2023/add-design)
- **Upstream:** [storytold/designcraft](https://github.com/storytold/designcraft), the project ADD Design is based on.

## The sample magazine

Every page below was laid out by ADD Design from code (`crates/engine/src/sample.rs`) and exported
by its own renderer. Try it yourself with `Help → Sample Document`, or start the app with
`--sample`.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/page-cover.png" alt="Magazine cover for The Spring Issue, No. 01: a dusk landscape of layered purple hills under a large pale sun, with the white serif headline The Quiet Art of Layout and an italic deck below" width="100%"><p align="center"><sub><b>Cover.</b> A full-bleed graphic frame, display type and an italic deck.</sub></p></td>
<td width="50%" valign="top"><img src="docs/images/page-2.png" alt="Feature opener titled Notes on the Grid, with an orange FEATURE · DESIGN kicker over a rule, an italic deck, a wide landscape picture with a small caption, and two columns of justified body text above a QUARTERLY folio" width="100%"><p align="center"><sub><b>Styles.</b> Kicker rule, headline, deck, caption and justified two-column body.</sub></p></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/images/page-3.png" alt="Three-column page of justified, hyphenated body text that wraps around a shaded pull quote reading The best layouts disappear. What remains is the story., with a gradient rule and SPRING ISSUE folio at the foot" width="100%"><p align="center"><sub><b>Threading, columns and text wrap.</b> One story flows through three columns and around the pull quote.</sub></p></td>
<td width="50%" valign="top"><img src="docs/images/page-4.png" alt="Coming Next page titled Color, Ink and Paper on a plum background, with four swatch circles labeled Ink Plum, Sunset, C=100 M=0 Y=0 K=0 and Paper Warm, above a short paragraph of body text" width="100%"><p align="center"><sub><b>Swatches.</b> Named colors and a CMYK process swatch, laid out as a palette.</sub></p></td>
</tr>
</table>

## Why ADD Design

- **Familiar.** A familiar layout, tools, menus, panels and shortcuts: spreads and parent pages,
  master pages, text frames, threaded text, paragraph and character styles, tables, text wrap and
  more. Everything is right where you expect it.
- **Beautiful type.** A Knuth–Plass paragraph composer (plus single-line), dictionary hyphenation
  (the public-domain Moby word list plus our own trained patterns), word, letter and glyph-scaling
  justification, keeps, optical margin alignment, columns, baseline grid, tabs, rules and shading.
  Line breaks are identical on screen and in PDF.
- **Fast.** Multithreaded SIMD rendering (vello_cpu), copy-on-write documents with O(1) undo
  snapshots, and cached composition.
- **Open.** A documented native format, IDML import and export, INDD import (through
  [indd-utils](https://github.com/storytold/indd-utils)), editable .pptx export, and PNG, PDF
  (PDF/X-4, PDF/A-2b) and EPUB export.

  No subscription, no licence server, no telemetry.
- **Agent-native.** Every menu item, tool gesture, panel control and dialog can be driven over a
  JSON control channel and an **MCP server**, so Claude and other agents can lay out and edit
  documents like a designer. See [`docs/control-protocol.md`](docs/control-protocol.md) and
  [`docs/mcp.md`](docs/mcp.md).
- **Everywhere.** One Rust codebase for desktop and the web.

## Quick start

The egui frontend requires Rust 1.95 or newer (including its shared `craft-ui` components).

```sh
cargo run --release -p add-design                         # desktop app (start screen)
cargo run --release -p add-design -- --sample             # open the sample magazine
cargo run --release -p add-design -- --sample --control 7979   # + JSON control channel
cargo run --release -p add-design-cli -- run --sample --all-pages out/       # headless: render every page to PNG
cargo run --release -p add-design-cli -- commands         # list every command
cargo run --release -p add-design-cli -- script --help    # command script syntax (docs/agents.md)
cargo xtask ci                                             # fmt, clippy, tests, assets, layering, wasm
```

Japanese text (UI and documents) uses fonts from
[storytold/craft-fonts](https://github.com/storytold/craft-fonts), an optional build input (font
files are never committed here; see the public
[craft-fonts integration guide](https://github.com/storytold/craft-fonts/blob/main/docs/integration.md)
for build instructions):

```sh
git clone https://github.com/storytold/craft-fonts ../craft-fonts
CRAFT_FONTS_DIR="$PWD/../craft-fonts" cargo run --release -p add-design   # absolute path
```

Without it, Japanese falls back to the system's fonts (none on the web). Release builds always
include it.

To drive a running app, send JSON lines to `127.0.0.1:7979`. The protocol is described in
[`docs/control-protocol.md`](docs/control-protocol.md).

### Logs

The desktop app writes its `log` records to standard error and to `logs/add-design.log` in the
settings directory, beside `ui.json` and `prefs.json` (Linux `~/.config/add-design/logs/`, or
`$XDG_CONFIG_HOME/add-design/logs/`; macOS `~/Library/Application Support/ADD Design/logs/`;
Windows `%APPDATA%\ADD Design\logs\`). A start launched from a desktop menu or the Dock has no
terminal, so this file is what to attach to a bug report: the graphics adapters found and the
one drawing, why the app stopped (also when its window never opened), the crash guard's panic
report and a failed crash-recovery save land there. Each launch moves the previous log to `add-design.1.log`
(and that one to `add-design.2.log`), so the log of a run that crashed survives the next start.
The file stops growing at 16 MiB. `--version` writes no file.

| Variable | Effect |
|---|---|
| `RUST_LOG` | Log levels for standard error and the log file. Default: `info` for ADD Design's own crates, `warn` for everything else. env_logger-style directives replace that, e.g. `RUST_LOG=debug`, `RUST_LOG=warn,add_design_render=trace` or `RUST_LOG=info,wgpu_core=warn`; a directive ending in `*` covers every target starting with it (`add_design*=debug`). |
| `WGPU_BACKEND` | The graphics backend that composites the window: `dx12`, `vulkan`, `gl` or `metal` (a comma-separated list lets wgpu choose among them). Default: DirectX 12 on Windows, Vulkan on Linux, Metal on macOS, with OpenGL as the fallback. Setting it also turns off the start-up fallback described below. |
| `WGPU_POWER_PREF` | The kind of GPU that draws the window: `low` (integrated), `high` (discrete) or `none` (the system's order). Default: the GPU that drives the primary display, then `low` on Windows and macOS and `none` elsewhere. |
| `WGPU_ADAPTER_NAME` | The graphics adapter by (part of) its name, any case (`nvidia`, `radv`, `intel`); the log lists the names. |
| `WGPU_VALIDATION_INDIRECT_CALL` | `1` turns wgpu's check of indirect draw arguments back on. ADD Design draws nothing indirectly and turns it off: the compute shader it needs failed to compile on an Intel Mac and lost the graphics device (storytold/designcraft#334). |

The logger is `apps/add-design/src/logging.rs`; the web build logs to the browser console instead.

### Portable mode

A file named `portable.txt` next to the executable (on macOS, next to `ADD Design.app`) makes the install portable: settings, logs and
crash recovery are kept in a `AddDesignData` folder beside it instead of the per-user folders
above. The Windows portable zip ships with one; delete it to go back to `%APPDATA%\ADD Design`.
If `AddDesignData` cannot be written (a copy unzipped into Program Files), the per-user folders
are used instead and the log and the status bar say so.
`ADD_DESIGN_CONFIG_DIR` still takes precedence. The code is `apps/add-design/src/profile.rs`.

### Graphics backend and processor

The canvas is rendered on the CPU; the GPU only composites the interface, through wgpu, so any
adapter that can show the window will do. The code is `apps/add-design/src/gpu.rs` (the adapter)
and `apps/add-design/src/gpu/backend.rs` (the backend).

- **Backend.** A graphics driver that faults takes the process down before any Rust code can
  catch it, so each start creates its wgpu instance with one backend, chosen before the window
  exists: on Windows DirectX 12, then OpenGL, then Vulkan, each on its own (creating an OpenGL
  instance crashed inside AMD's `atio6axx.dll`, storytold/designcraft#167, and creating a Vulkan instance loads every
  installed Vulkan driver, of which a faulty one can crash the app); on Linux Vulkan with OpenGL
  beside it, then OpenGL alone; on macOS Metal. Seen in the wild: on an AMD hybrid-graphics laptop
  (a Radeon RX 6800M beside an integrated Radeon) the AMD Vulkan driver faulted at the first
  present, which is why DirectX 12 is the Windows default.
- **A start that never showed a frame is remembered:** `gpu.json` in the settings directory
  records the backend being tried until the first frame has been presented. A record left behind
  means that backend crashed (or the app was killed) at start-up, so the next start tries the next
  backend and says so in the status bar. The list starts over once every backend has failed, or
  with a new ADD Design version; delete the file or set `WGPU_BACKEND` to start afresh.
- **Adapter.** Among the adapters of those backends, the app picks the one that draws the window
  (eframe's `native_adapter_selector`): adapters that report they can't present to the window are
  never tried; then the one `WGPU_ADAPTER_NAME` names; hardware before software (llvmpipe, WARP);
  the native backends before OpenGL; the GPU that drives a display, and among those the one that
  drives the primary display; then the power preference; then a GPU's DirectX 12 adapter before its
  Vulkan one. A GPU without a monitor is the wrong one even when it can present: Windows has to
  copy every frame to the GPU that shows it, and an integrated GPU's driver reset under that,
  losing the graphics device or blanking every monitor for minutes. Windows says which GPU drives
  which display (`EnumDisplayDevices`), Linux through `/sys/class/drm` (a built-in `eDP`, `LVDS` or
  `DSI` panel counts as the primary display); on macOS, or when nothing matches, the power
  preference decides: power saving on Windows and macOS, the system's order elsewhere (Mesa puts
  the GPU the desktop runs on first, and a Wayland compositor may refuse frames from another GPU).
  `WGPU_POWER_PREF` replaces this with the user's choice of kind.
- **If the window fails on its adapter while starting up** (an error from wgpu, such as a lost
  device, or a panic inside wgpu, egui-wgpu or naga during the first frames), the app starts
  again without that adapter and tries the next one, telling which in the status bar; the run that
  failed keeps its log as `add-design.1.log`. When no adapter of the start's backends is left, it
  starts again with the next backend. Software renderers (WARP, llvmpipe) come last: they are
  passed over while another backend is left to try, and allowed once no graphics processor could
  show the window. On Unix the new app replaces the process (an AppImage stays mounted); on
  Windows it starts beside it. Adapters are told apart by backend and PCI ids, or by name where the
  backend reports no ids (Metal lists every GPU of a dual-GPU Mac as `0000:0000`). What was left
  out travels in the restarted app's `--gpu-skip=` argument (`Vulkan:1002:164e`, `Metal:Intel
  Iris Pro Graphics`, or a whole backend such as `Dx12`), one more on each restart, so the
  restarts end. When nothing is left, the app logs why and exits with an error. Documents
  recovered after a crash stay in the recovery folder until they are saved or closed, so a restart
  never loses them.
- **If the window's first frame is late** (20 seconds after the app was created and the files
  named at the start opened), the log and the status bar say so. The adapter counts as hanging,
  and the app starts again without it, only when the UI thread has been stuck in the graphics
  stack, outside ADD Design's own code, for 60 seconds while the window wasn't known to be
  minimized, covered or in the background. A large document composing on a slow machine never
  counts.
- **The log** lists the GPUs that drive a display (`display GPUs (PCI vendor:device): 10de:2204
  (primary)`), every adapter with whether it drives a display, the one drawn on and why (`drawing
  on NVIDIA GeForce RTX 3090 (Dx12, DiscreteGpu): it drives the primary display`), and the driver
  version. That is the first thing to look for in a report of a window that stays black or never
  opens.
- On Linux with Mesa, `MESA_VK_DEVICE_SELECT=10de:2f04!` (vendor:device as `vulkaninfo --summary`
  or `lspci -nn` show it) leaves only that GPU to Vulkan, and `DRI_PRIME=1` picks the other GPU.

### Web

```sh
cd apps/add-design-web && trunk build --release          # → dist/web (serve it with any static server)
cd apps/add-design-web && trunk serve --release          # http://127.0.0.1:8767
```

You need [trunk](https://trunkrs.dev) and the `wasm32-unknown-unknown` target. The same app runs
through eframe's web runner on WebGPU, falling back to WebGL2 (`?webgl` forces it; `?sample` opens
the sample magazine). Open and Place use the browser's file picker, and dropping files works too.
Save and Export download the file. The web build has no control channel.

## Architecture

ADD Design is an engine-first Cargo workspace with enforced layering (`cargo xtask layers`). The
egui frontend is a separate crate, so the UI can be swapped without touching the engine.

| Layer | Crates |
|---|---|
| L0 | `geom` (paths, units & measurement parsing, corner options) · `color` (CMYK/RGB/Lab, swatches, tints, gradients) |
| L1 | `doc` (spreads, pages, parents, layers, frames, stories, styles) · `fonts` (font DB, shaping, outlines) |
| L2 | `compose` (the text engine) · `images` |
| L3 | `render` (vello_cpu) · `pdf` · `idml` · `epub` · `pptx` · `textimport` · `format` |
| L4 | `tools` (pointer events → commands + overlays) |
| L5 | `engine` (session, history, command registry) |
| L6 | `ui-egui` (publishing UI, control channel) · `mcp` |
| L7 | `apps/add-design`, `apps/add-design-cli`, `apps/add-design-web` |

- **Status and milestones:** [ROADMAP.md](ROADMAP.md) (stage: pre-alpha); feature assessment: [`docs/target-app-parity.md`](docs/target-app-parity.md); known gaps: [`docs/gaps.md`](docs/gaps.md)
- **Contributor and agent rules** (clean-room, asset policy, quality gates): [`AGENTS.md`](AGENTS.md)
- **Bundled assets:** every one is listed with its licence in [`ASSETS.md`](ASSETS.md)
- **App icon:** the ADD brand mark with the DESIGN label, on ADD navy `#0504AA`; see [`assets/app-icon/`](assets/app-icon/README.md)

## Downloads

The [latest release](https://github.com/DanielPierre2023/add-design/releases/latest) on GitHub has
the Windows builds, and [all releases](https://github.com/DanielPierre2023/add-design/releases) has
earlier versions. `<ver>` in the file names is the version number, and `SHA256SUMS.txt` lists a
checksum for every file. ADD Launcher installs and updates ADD Design from these releases.

### Windows

| Build | Installer | Portable |
|---|---|---|
| x64 (64-bit Intel/AMD) | `add-design-<ver>-windows-x64.msi` | `add-design-<ver>-windows-x64-portable.zip` |

The files are not code-signed yet, so Windows SmartScreen warns on first launch: choose
**More info**, then **Run anyway**. ADD Launcher and the in-app updater check every download
against `SHA256SUMS.txt`.

The MSI installs for your account only by default, without administrator privileges, under
`%LOCALAPPDATA%\Programs\ADD\ADD Design`; choose "Everyone on this computer" on its first page, or
pass `ALLUSERS=1` from an elevated terminal, to install for all users. The portable zip runs from
any folder: its `portable.txt` keeps the settings, logs and crash recovery in an `AddDesignData`
folder next to `add-design.exe` (see [Portable mode](#portable-mode)).

### Other systems

ADD Design's releases are built for Windows x64 only. The source still builds for macOS, Linux,
FreeBSD and the web: see [Quick start](#quick-start) and [Web](#web).

## License and credits

ADD Design is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the DesignCraft contributors; modifications Copyright (c) 2026
ADD Individual Solutions Ltd. Required notices are in [NOTICE](NOTICE).

Bundled fonts, icons, images and other assets keep their own open licenses; each one is listed
with its author, source and license in [ASSETS.md](ASSETS.md).

The bundled fonts, and the craft-fonts fonts embedded by release builds, are under the SIL Open
Font License; all UI icons are drawn in code and are original.

The ADD name and the ADD mark (the app icon, [`assets/app-icon/`](assets/app-icon/)) are ADD
Individual Solutions Ltd's. The ArtCraft name and logos of the original DesignCraft are not part of
ADD Design.

<br>

<p align="center">
  <img alt="" src="assets/app-icon/hicolor/32x32/apps/com.addindividualsolutions.add-design.png" width="28"><br>
  <sub>Made by ADD Individual Solutions Ltd, based on <a href="https://github.com/storytold/designcraft">DesignCraft</a> by the ArtCraft team and community.</sub>
</p>
