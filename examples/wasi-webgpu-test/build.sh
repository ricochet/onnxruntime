#!/bin/bash
# Copyright (c) Microsoft Corporation. All rights reserved.
# Licensed under the MIT License.

set -e

echo "Building WASI WebGPU test component..."

# Build the component
cargo component build --release

echo "Build complete!"
echo "Output: target/wasm32-wasip2/release/wasi_webgpu_test.wasm"
echo ""
echo "To run with wasmtime + wasi-gfx-runtime:"
echo "  wasmtime run --wasm component-model target/wasm32-wasip2/release/wasi_webgpu_test.wasm"
