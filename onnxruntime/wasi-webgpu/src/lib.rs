// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

//! ONNX Runtime WASI WebGPU bindings
//!
//! This crate provides WASI Component Model bindings for the wasi:webgpu interface,
//! allowing ONNX Runtime to use WebGPU through WASI when compiled to WebAssembly.

#![cfg_attr(target_family = "wasm", no_std)]

#[cfg(target_family = "wasm")]
mod bindings {
    wit_bindgen::generate!({
        world: "imports",
        path: "../wit",
    });
}

#[cfg(target_family = "wasm")]
pub use bindings::wasi::webgpu::webgpu::*;

#[cfg(target_family = "wasm")]
pub mod c_api;

// Re-export for C FFI
#[cfg(target_family = "wasm")]
pub use c_api::*;

#[cfg(not(target_family = "wasm"))]
compile_error!("This crate is only intended for wasm32-wasip2 target");
