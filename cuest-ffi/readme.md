# cuEST FFI bindings

Raw, unsafe Rust FFI bindings (1:1 with the C API) for
[cuEST](https://developer.nvidia.com/cuest) (CUDA Electronic Structure
Toolkit), NVIDIA's library for GPU-accelerated electronic structure
computations.

This crate is not an official NVIDIA project. cuEST itself, including its
headers and shared library, is proprietary NVIDIA software and is not
distributed with this crate; obtain it from NVIDIA. Users should prefer a safe
wrapper crate (`cuest-cudarc`) over using this crate directly.

| Resources | Badges |
|--|--|
| Crate | [![Crate](https://img.shields.io/crates/v/cuest-ffi.svg)](https://crates.io/crates/cuest-ffi) |
| API Document | [![API Documentation](https://docs.rs/cuest-ffi/badge.svg)](https://docs.rs/cuest-ffi) |
| Repository | [![Repository](https://img.shields.io/badge/github-RESTGroup%2Fcuest--rs-blue.svg)](https://github.com/RESTGroup/cuest-rs) |
| Bound library | [![cuEST v0.2.2 \| v0.3.0](https://img.shields.io/badge/cuEST-v0.2.2%20%7C%20v0.3.0-76b900.svg)](https://developer.nvidia.com/cuest) |

cuEST is available from NVIDIA; the
[cuEST documentation](https://docs.nvidia.com/cuda/cuest/index.html) covers
installation and the C API this crate binds.

## API version features

The bindings for several cuEST API versions live in one module with
cumulative cargo features:

- `api-v0_2`: base API (cuEST v0.2.2)
- `api-v0_3`: extends `api-v0_2` (cuEST v0.3.0) — direct (integral-direct)
  J/K, grid-k exchange, Hessian computes, DF MO integrals derivative

Items introduced after the base version carry
`#[cfg(feature = "api-v0_3")]` gates, in both loading modes. Items removed by
a newer API (reserved `CUEST_*_PARAMETERS_NONE = 0` placeholders replaced by
real attributes) stay visible only when binding that older API. The version
constants (`CUEST_VERSION`, `CUEST_VER_*`) switch with the selected level.

## Loading modes

The API version and the loading mode are selected independently:

- **Dynamic loading** (`dynamic_loading`): the cuEST shared library is loaded
  at runtime via `libloading`. Set the `CUEST_DYLOAD` environment variable to
  the shared library path, or let the crate search standard locations
  (`LD_LIBRARY_PATH`, conda/python environments including the `nvidia-cuest`
  pip wheel layout, system directories). See the `ffi::loader` module
  documentation for the full search order. Symbols resolve lazily per
  function: a missing
  symbol panics at the first call of that function.
- **Static linking** (`static_linking`): links `libcuest` at build time. Set
  `CUEST_LIB_DIR` to the cuEST installation prefix if it is not in a standard
  location. Programs linking cuEST must also link cuBLAS and cuSolver from
  the CUDA toolkit (set `CUDA_HOME` if it is not in a standard location).
- **Fallback** (`fallback_dynamic_loading`, default): dynamic loading unless
  an explicit loading mode is enabled.

For example, to bind the v0.2.2 API with dynamic loading:
`--no-default-features --features api-v0_2,dynamic_loading`.

## Usage

```rust
use cuest_ffi::ffi::*;

let mut params = std::ptr::null_mut();
let status = unsafe { cuestParametersCreate(CUEST_HANDLE_PARAMETERS, &mut params) };
assert_eq!(status, CUEST_STATUS_SUCCESS);
```

`cuestStatus_t` return codes are the only error channel of the cuEST C API;
the `status` module provides `status_to_str` for human-readable messages.
Loading the library (`cuestCreate`) requires an NVIDIA GPU and a CUDA-capable
driver; JIT-compiled kernels are cached under `~/.cuest_cache` by default
(configurable via the `CUEST_HANDLE_PARAMETERS_JIT_CACHE_DIR` parameter).

## Bindings generation

Bindings are auto-generated from the cuEST public C headers by the
`generate-ffi` tool under `bindings_generator/` (outside the cargo workspace,
so its build dependencies stay out of the crates' dependency graph; bindgen as
a library + syn/quote post-processing, cudarc-style). Enums are generated as
`#[repr(transparent)]` newtypes with global constants (bindgen
`newtype_global` style): same C ABI, nominally typed, and any integer value
(including future enum members) remains valid. Headers are not vendored in
this repository (proprietary NVIDIA software).

```bash
CUEST_INSTALL_DIR_V0_2=/path/to/cuest-0.2.2 \
CUEST_INSTALL_DIR_V0_3=/path/to/cuest-0.3.0 \
    cargo run --locked --manifest-path bindings_generator/Cargo.toml
```

The tool diffs the header sets: additions are gated on the new API's feature,
removals are kept gated to the older API, and any changed signature, struct
field or enum value aborts the generation. `-- --check` verifies that the
committed files match a fresh regeneration; the tool's `Cargo.lock` is
tracked and `--locked` keeps regeneration on those dependency versions.
Never edit the generated files
(`src/ffi/{mod,loader,ffi_content}.rs`) manually; `src/lib.rs`,
`src/status.rs` and `build.rs` are hand-written.

## Testing

`cargo test -p cuest-ffi cpu` runs the pure-Rust unit tests (`cpu_*` — status
mapping, the version canary and the API-surface gate; no cuEST library
needed). The dynamic-loading smoke test is `gpu_parameters_create_destroy`
(`#[ignore]`d) and needs a local cuEST installation and CUDA libraries:

```bash
CUEST_DYLOAD=/path/to/libcuest.so LD_LIBRARY_PATH=/usr/local/cuda/lib64 \
    cargo test -p cuest-ffi gpu -- --ignored
```

## AI assistance

This project is developed with the help of AI assistance (mainly using Claude
Code with customized LLM models). See CLAUDE.md and git history for details.

## License

Apache-2.0. This project is not affiliated with NVIDIA Corporation. It
contains AI-generated bindings derived from the public cuEST C API;
the cuEST library and its headers are licensed separately by NVIDIA under the
NVIDIA cuEST license agreement.
