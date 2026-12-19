# build-assets

Run the AmberLume **asset/shader builder** and (optionally) locate a generated
symbol.

## Why

The builder is a standalone binary (`cargo run -p builder`) — it is **not** a
`build.rs` and is **not** run automatically by `cargo build`. Crates `include!`
their generated manifests, so a fresh checkout does not compile until the builder
has run once. After you add, rename, or edit a shader/asset, the generated
manifests and the packed `*.alpaca` archives are **stale** until you run the
builder by hand. This script is that step, plus a shortcut to read back the
generated constant names.

## Usage

```bash
ai_tools/build-assets.sh                 # build everything
ai_tools/build-assets.sh occlusion       # build, then grep the manifest for "occlusion"
```

## What it does

1. `cd` to the workspace root and run `cargo run -p builder`.
2. Print the directory of the regenerated manifests, `target/generated/`.
3. If a pattern is given, `grep -ni` every `resources.rs` there for it (to find
   the generated constant name).

## What the builder generates

| Output | Path | Use |
|--------|------|-----|
| Typed manifest of a crate | `target/generated/<crate>/resources.rs` | **Read this** to find a symbol: `shaders::MAIN` in `amber_lume/resources.rs`, `meshes::FOX` in `core/resources.rs`. The crate includes it from `src/resource_manifest.rs`; other crates use it through the owner, e.g. `core::resource_manifest`. |
| SPIR-V / intermediates | `target/generated/alpaca/**` | Compiled shader/asset blobs. |
| Texture intermediates | `target/generated/intermediate/**/*.ktx2`, `target/generated/intermediate/<bc7|astc>/**/*.TEXTURE` | UASTC KTX2 from `ktx create`, then the textures cooked for each platform. |
| Packed archives | `target/distribution/<platform>/assets/*.alpaca` | What the engine loads at runtime: `desktop` (BC7) and `android` (ASTC 4x4). |
| Incremental cache | `target/generated/.builder_cache.bin` | blake3 content hashes + shader `import` deps (from `slangc -depfile`). |

Constant naming: file stem, uppercased, non-alphanumerics → `_`, duplicates
suffixed `_0/_1`. Example: `gtao_depth/gtao_depth.shader` → `shaders::GTAO_DEPTH`.

## Interpreting the result

- **Exit 0** + a final `Cache: untouched=.. touched=.. new=.. (N orphan removed)`
  line + no `Error while dispatching task!` lines = success.
- The builder logs at `builder=trace` (INFO lines like `Compiling shader…`,
  `Cached shader…`, `Writing data into…`). `RUST_LOG` is ignored.
- **A shader with a compile error does not fail the build**: `slangc` prints the
  diagnostic (file, line, `error[E…]`) to stderr, the builder logs
  `Error while dispatching task! slangc failed with exit status …`, and the exit
  code stays 0. Check the output for those lines after editing a shader.

## Inputs

- Slang shaders: `<crate>/assets/shaders/**` of every workspace crate (the list
  comes from `cargo metadata`); legacy shaders are in `amber_lume/assets/shaders/`.
  A program is a `.shader` file holding every stage of one pipeline (entry points
  marked `[shader("...")]`); `.slang` files are modules pulled in with `import`
  and are not compiled directly. A shader's key is its package name plus its path
  inside `assets`, e.g. `amber_lume/shaders/main/main.spv`. Requires `slangc` in
  `PATH`.
- glTF assets: `target/generated/prebuild/<crate>/models/**`, written by the
  Blender export step (`blender/export_blender_assets.sh`, run from `blender/`)
  from each crate's `assets/models/` (the content of `lume/core` is in
  `lume/core/assets/models/`). Their keys follow the same rule:
  `core/models/boxes/box_red.MESH`.

## Related files

- `builder/src/main.rs` — entry point.
- `builder/src/cargo_metadata/` — the workspace crates from `cargo metadata`.
- `builder/src/manifest.rs` — generates each crate's `resources.rs`.
- `builder/src/processors/shader/shader_processor.rs` — Slang → SPIR-V via the `slangc` CLI.
- `amber_lume/src/resource_manifest.rs`, `lume/core/src/resource_manifest.rs` — `include!` their crate's manifest.
