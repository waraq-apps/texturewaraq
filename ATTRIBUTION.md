# Attribution

Every bundled non-code asset in this repository, with its author, source and license. The rule:
**each asset gets a row here in the same change that adds it.** The code and
original assets are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)); third-party assets must be permissively
licensed and keep their license file next to them.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icon/*` | TextureWaraq app icon | Project owner (Waraq) | Waraq Design System `logos/texturewaraq.*` | Owner's artwork (`assets/app-icon/LICENSE.txt`) |
| `crates/ui-egui/assets/fonts/IBMPlexSansArabic-400.ttf` | IBM Plex Sans Arabic | IBM Corp. | https://github.com/IBM/plex | SIL OFL 1.1 (`crates/ui-egui/assets/fonts/OFL-IBMPlexSansArabic.txt`) |
| `waraq-i18n/` | Translation catalogs, product names changed | The original translators and contributors | see `waraq-i18n/LICENSE-*` | MIT OR Apache-2.0 (`waraq-i18n/LICENSE-*`) |
| `assets/hdr/studio_small_09_512.hdr` | Studio Small 09: a small photo studio with octaboxes on a white infinity cyc, equirect HDR reduced to 512×256 (2×2 box filter, Radiance RLE); lights the Properties panel's material orbs | Sergej Majboroda (Poly Haven) | [Poly Haven release](https://polyhaven.com/a/studio_small_09), [1K Radiance HDR](https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/1k/studio_small_09_1k.hdr) (MD5 `d5d7eb9d26d341d6aa4d11c1a54fd97c`) | [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/) |

Native autosave recovery uses `same-file` to compare file identities. Copyright (c) 2017 Andrew Gallant.
The crate is available under Unlicense OR MIT. [Upstream source and licences](https://github.com/BurntSushi/same-file)

Export filename comparison uses `icu_normalizer` and its Unicode normalization data.
Copyright © 2020–2024 Unicode, Inc. [Unicode-3.0 license and notice](https://www.unicode.org/license.txt).
Native export tests use `tempfile` under [MIT OR Apache-2.0](https://github.com/Stebalien/tempfile#license).
Native shader caching uses `dirs` to locate the platform cache directory, under
[MIT OR Apache-2.0](https://codeberg.org/dirs/dirs-rs).

## Third-party assets compiled into the binary

These come from Rust crate dependencies (not files in this repository) and keep their licenses.

| Asset | Used for | Author | Source | License |
|---|---|---|---|---|
| Phosphor Icons (regular), via the `egui-phosphor` crate (vendored in `vendor/egui-phosphor` for egui 0.37) | Every UI icon (tools, layers, panels) | Phosphor Icons (Helena Zhang, Tobias Fried) | https://phosphoricons.com, https://github.com/amPerl/egui-phosphor | MIT (icons); crate MIT OR Apache-2.0 |
| egui default fonts (Ubuntu-Light, Hack, Noto Emoji, emoji-icon-font), via `epaint_default_fonts` | UI text; Ubuntu Light and Hack also as the built-in fonts for text alphas and decals | Canonical / Source Foundry / Google / Jessie Jung | https://github.com/emilk/egui | Ubuntu Font Licence 1.0, MIT + Bitstream Vera License, OFL 1.1, MIT |
| Only in builds made with the font catalogue: Inter Regular and SemiBold (desktop and web), from the pinned font catalogue (`crates/ui-egui/build.rs`) | Interface text | The Inter Project Authors | the pinned font catalogue | OFL 1.1 |
| Only in builds made with the font catalogue: BIZ UDPGothic Regular (desktop and web), Noto Sans CJK SC Regular (desktop) and Noto Sans Arabic Regular (desktop and web), from the pinned font catalogue (`crates/ui-egui/build.rs`) | Japanese, Chinese and Arabic UI text | The BIZ UDGothic Project Authors (Morisawa Inc.); The Noto Project Authors | the pinned font catalogue | OFL 1.1 |

Without the font catalogue, Chinese, Japanese, Korean and Arabic UI text uses the operating system's fonts at run
time (nothing is bundled); see [docs/localization-parity.md](docs/localization-parity.md).

## Native eyedropper dependencies

| Crate | Use | Upstream | License |
|---|---|---|---|
| `raw-window-handle` | Identify native application windows | https://github.com/rust-windowing/raw-window-handle | MIT OR Apache-2.0 OR Zlib |
| `winsafe` | Windows pointer and event handling | https://github.com/rodrigocfd/winsafe | MIT |
| `xcap` | Windows screen pixel capture | https://github.com/nashaofu/xcap | Apache-2.0 |
| `widestring` | Windows string handling through `xcap` | https://github.com/VoidStarKat/widestring-rs | MIT OR Apache-2.0 |
| `x11rb` | X11 pointer and pixel capture | https://github.com/psychon/x11rb | MIT OR Apache-2.0 |
| `x11rb-protocol` | X11 setup and Xauthority for the Linux pen startup probe | https://github.com/psychon/x11rb | MIT OR Apache-2.0 |
| `rustix` | Linux socket and hostname APIs for the X11 setup probe | https://github.com/bytecodealliance/rustix | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `zbus` | Wayland desktop color-picker portal | https://github.com/z-galaxy/zbus | MIT |

## Procedural content (no asset files)

Built-in environments (`crates/render/src/ibl.rs`), smart materials and procedurals
(`crates/engine/src/materials.rs`, `crates/compose/src/pattern.rs`), brush alphas
(`crates/paint/src/brush.rs`), meshes (`crates/geom/src/primitives.rs`) and shelf thumbnails
(`crates/ui-egui/src/thumbs.rs`) are generated in code by the original authors (MIT OR
Apache-2.0). None of them is derived from another product's presets, shaders, materials or images.
