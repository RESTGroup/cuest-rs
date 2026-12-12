# Generated FFI files of `cuest-ffi`

**Never edit manually** (they are overwritten by regeneration):

- `cuest-ffi/src/ffi/mod.rs` (module glue)
- `cuest-ffi/src/ffi/loader.rs` (dynamic-loading facts)
- `cuest-ffi/src/ffi/ffi_content.rs` (types/constants + function wrappers)

Hand-written files that may be edited: `cuest-ffi/src/lib.rs`,
`cuest-ffi/src/status.rs`, `cuest-ffi/build.rs`, `cuest-ffi/tests/*`.

## Regeneration

The bindings are generated from the cuEST public C headers by the
`generate-ffi` tool under `bindings_generator/` (excluded from the cargo
workspace: it is built, formatted and linted on its own; bindgen as a
library + syn/quote post-processing); headers are **not** vendored in this repository
(proprietary NVIDIA software). Bindings for **several cuEST API versions**
live in one module with cumulative cargo features (`api-v0_2` base,
`api-v0_3` extends it): additions are gated on the new API's feature in both
loading modes; removals (reserved `CUEST_*_NONE` placeholders replaced by
real attributes) are kept gated to the older API; version constants
(`CUEST_VERSION`, `CUEST_VER_*`) switch by cfg; any other common-item change
aborts the generation.

Run from the repository root:

```bash
CUEST_INSTALL_DIR_V0_2=/path/to/cuest-0.2.2 \
CUEST_INSTALL_DIR_V0_3=/path/to/cuest-0.3.0 \
    cargo run --locked --manifest-path bindings_generator/Cargo.toml
```

The tool has its own manifest (`bindings_generator/Cargo.toml`): use
`--manifest-path bindings_generator/Cargo.toml` for `cargo fmt`/`cargo clippy`
too (CI does; `cargo fmt --all` at the root no longer covers it).

Requirements: a Rust toolchain with `libclang` available (as for bindgen).
The tool's `Cargo.lock` is tracked and bindgen is pinned exactly (`=0.73.2`),
so the committed output stays reproducible; pass `--locked`, and commit the
lockfile whenever the tool's dependencies change. `-- --check` regenerates
into a temporary directory and fails on drift between the committed files
and a fresh run (run it after any change to the tool; GitHub CI cannot, since
the headers are proprietary).

## Version bumps

When adding a cuEST version (say v0.4.0):

1. Add a row to `VERSIONS` in `bindings_generator/src/main.rs` and a
   cumulative feature `api-v0_4 = ["api-v0_3"]` to both crate manifests.
2. Re-run the tool (above) and resolve any non-additive diff it reports.
3. Update the version canary (`cpu_version_macros`) and the API-surface gate
   (`cpu_api_surface_gate`) in `cuest-ffi/src/status.rs`, the new status
   codes in `status_to_str`, and the readme badges/tables in both crates.
4. Check the upstream release notes for behavioral changes (changed numerical
   schemes, removed enum values, ...) and review the generated diff.

## Loading modes

`build.rs` resolves the three mode features: `dynamic_loading` and
`static_linking` are explicit (mutually exclusive; the build fails when both
are on); `fallback_dynamic_loading` (in `default`) enables dynamic loading
unless an explicit mode is on, via
`cargo:rustc-cfg=feature="dynamic_loading"`. A build with none of the three
fails by design. CI therefore cannot use `--all-features` (it would enable
both explicit modes); the feature matrix covers the combinations instead.

There is no build-time API-version detection: the crate binds exactly the
API levels selected by features, and `cuest-cudarc` warns (and accepts) when
the loaded library's `(major, minor)` differs from the bound one.
