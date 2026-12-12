//! FFI bindings for cuEST (CUDA Electronic Structure Toolkit).
//!
//! This crate provides raw, unsafe FFI bindings to the cuEST C API,
//! one-to-one with the C declarations. Prefer a safe wrapper (e.g.
//! `cuest-cudarc`) over using this crate directly.
//!
//! The bindings are auto-generated from the cuEST public C headers by the
//! `generate-ffi` tool under `bindings_generator/`; do not edit them manually.
//!
//! cuEST itself is NVIDIA proprietary software and is not distributed with
//! this crate; see the readme for how to obtain it and point this crate to it.
//!
//! # API version features
//!
//! - `api-v0_2`: base API (cuEST v0.2.2)
//! - `api-v0_3`: extends `api-v0_2` (cuEST v0.3.0; direct J/K, grid-k exchange,
//!   Hessian computes, DF MO derivative)
//!
//! Features are cumulative: enabling `api-v0_3` also enables everything from
//! earlier versions. Items introduced after the base version carry
//! `#[cfg(feature = "api-v0_3")]` gates; items removed by a newer API stay
//! visible only when binding that older API.
//!
//! # Loading modes
//!
//! - **Dynamic loading** (`dynamic_loading`): `libcuest` is loaded at runtime
//!   via `libloading`. Set `CUEST_DYLOAD` to the library path, or let the crate
//!   search standard locations (see the `ffi` module documentation).
//! - **Static linking** (`static_linking`): links `libcuest` at build time. Set
//!   `CUEST_LIB_DIR` if the library is in a nonstandard location.
//! - **Fallback** (`fallback_dynamic_loading`, default): dynamic loading unless
//!   one of the explicit modes above is enabled.
//!
//! The API version and the loading mode are selected independently, e.g.
//! `--no-default-features --features api-v0_2,dynamic_loading`.

// Doxygen markers in the cuEST header comments (`[in]`, `[out]`, `<N>`, ...)
// are not rustdoc links or HTML; keep the original comment text as-is.
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_snake_case)]

pub mod ffi;
pub mod status;
