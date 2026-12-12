# Changelog

## v0.2.0 -- unreleased

Breaking:

- Bind several cuEST API versions over cumulative cargo features:
  `api-v0_2` (base, cuEST v0.2.2) and `api-v0_3` (default; cuEST v0.3.0 —
  direct J/K, grid-k exchange, Hessian computes, DF MO integrals derivative).
  Items introduced after the base version are `#[cfg]`-gated per API level in
  both loading modes; items removed by a newer API (reserved
  `CUEST_*_PARAMETERS_NONE` placeholders replaced by real attributes) stay
  visible only when binding the older API; `CUEST_VERSION`/`CUEST_VER_*`
  switch with the selected level.
- Replace the `ffi_static`/`ffi_dynamic` module split by one unified `ffi`
  module (`cuest_ffi::ffi`) in the current cudarc style: one `unsafe fn`
  wrapper per C function that resolves its symbol lazily on first use
  (`dynamic_loading`) or calls the linked symbol (`static_linking`).
  `dyload_lib()`/`DyLoadLib` are replaced by the module-level `lookup`,
  `try_lookup_ptr`, `lookup_ptr` and `loaded_library_paths`; a missing symbol
  now panics at the first call of that function instead of at the first call
  of any function.
- Make the loading modes explicit features: `dynamic_loading`,
  `static_linking` and the default `fallback_dynamic_loading` (dynamic
  loading unless an explicit mode is enabled). `--no-default-features` must
  now select a loading mode; enabling both explicit modes is a build error.

Internal:

- The generator moves to the `generate-ffi` tool under `bindings_generator/`,
  outside the cargo workspace (bindgen as a library + syn/quote
  post-processing; the python script is removed).
  It diffs all configured header installs, gates additions/removals, and
  supports `-- --check` drift verification against the committed files.
- `status_to_str` maps the cuEST v0.3.0 status codes
  (`UNRECOVERABLE_ERROR`, `UNRECOVERABLE_ON_ENTRY`, `EXCEEDS_MAX_L`).

## v0.1.0 -- 2026-10-09

Initial release of `cuest-ffi`, the raw cuEST bindings.

- Auto-generated Rust FFI bindings (1:1 with the C API) for cuEST v0.2.2,
  produced by `scripts/generate_ffi.py` (bindgen + tree-sitter post-processing).
- Loading modes: dynamic loading via `libloading` (default, `dynamic_loading`
  feature) with runtime library search (`CUEST_DYLOAD`, `LD_LIBRARY_PATH`,
  conda/python environments, system paths); static linking via
  `--no-default-features` (`build.rs` emits the link flags for `cuest`, and the
  mandatory `cublas`/`cusolver` co-links).
- `status` module with `status_to_str` for human-readable `cuestStatus_t`
  return codes.
- Enums generated as `#[repr(transparent)]` newtypes with global constants, so
  any integer value (including future enum members) stays valid.
