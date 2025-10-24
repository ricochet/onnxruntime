# ONNX Runtime WASI WebGPU Execution Provider

This directory contains the WASI WebGPU execution provider for ONNX Runtime, which enables GPU-accelerated inference in WebAssembly using the WASI graphics proposal (wasi-gfx).

## Overview

The WASI WebGPU execution provider allows ONNX Runtime to leverage GPU compute capabilities when running as a WebAssembly component using WASI Preview 2. This is implemented using:

- **wasi:webgpu**: The WASI graphics API for WebGPU access
- **wasip2**: WASI Preview 2 (Component Model)
- **wasi-gfx-runtime**: The runtime implementation for testing
- **wasmtime**: The WebAssembly runtime with WASI support

## Architecture

```
┌─────────────────────────────────────┐
│   ONNX Runtime C++ Core             │
│                                     │
│   ┌───────────────────────────┐   │
│   │ WasiWebGpuExecutionProvider│   │
│   └────────────┬──────────────┘   │
│                │                    │
│   ┌────────────▼──────────────┐   │
│   │  C API (wasi_webgpu.h)    │   │
│   └────────────┬──────────────┘   │
└────────────────┼──────────────────┘
                 │ FFI
┌────────────────▼──────────────────┐
│   Rust WASI WebGPU Bindings       │
│                                    │
│   ┌──────────────────────────┐   │
│   │  wit-bindgen generated   │   │
│   │  bindings (c_api.rs)     │   │
│   └────────────┬─────────────┘   │
└────────────────┼─────────────────┘
                 │ Component Model
┌────────────────▼─────────────────┐
│   wasi:webgpu WIT Interface      │
│   (WebAssembly Interface Types)  │
└────────────────┬─────────────────┘
                 │
┌────────────────▼─────────────────┐
│   wasi-gfx-runtime               │
│   (Wasmtime + GPU backend)       │
└──────────────────────────────────┘
```

## Directory Structure

```
wasi-webgpu/
├── Cargo.toml              # Rust project configuration
├── src/
│   ├── lib.rs              # Main Rust library
│   └── c_api.rs            # C FFI wrapper
├── wit/                    # WIT interface definitions
│   ├── webgpu.wit          # wasi:webgpu interface
│   ├── imports.wit         # Interface imports
│   └── deps/               # WIT dependencies
└── include/
    └── wasi_webgpu.h       # C header for ONNX Runtime

onnxruntime/core/providers/wasi-webgpu/
├── wasi_webgpu_execution_provider.h      # Execution provider header
├── wasi_webgpu_execution_provider.cc     # Execution provider implementation
├── wasi_webgpu_provider_factory.h        # Provider factory header
└── wasi_webgpu_provider_factory.cc       # Provider factory implementation
```

## Building

### Prerequisites

1. **Rust with wasm32-wasip2 target**:
   ```bash
   rustup target add wasm32-wasip2
   ```

2. **WASI SDK** (for building ONNX Runtime):
   ```bash
   # Download from https://github.com/WebAssembly/wasi-sdk/releases
   export WASI_SDK_PATH=/path/to/wasi-sdk
   ```

3. **wasmtime** (for running tests):
   ```bash
   cargo install wasmtime-cli
   ```

4. **wasi-gfx-runtime** (for testing):
   ```bash
   git clone https://github.com/wasi-gfx/wasi-gfx-runtime
   cd wasi-gfx-runtime
   cargo build --release
   ```

### Build Commands

Build ONNX Runtime with WASI WebGPU support:

```bash
cd onnxruntime
./build.sh --config Release \
           --build_wasm \
           --use_wasi_webgpu \
           --cmake_extra_defines \
           CMAKE_TOOLCHAIN_FILE=$WASI_SDK_PATH/share/cmake/wasi-sdk.cmake \
           CMAKE_SYSTEM_NAME=WASI
```

## Testing

### Running Tests with wasi-gfx-runtime

```bash
# Build a simple test component
cd examples/wasi-webgpu-test
cargo component build --release

# Run with wasmtime using wasi-gfx-runtime
wasmtime run --wasm component-model \
             --wasi preview2 \
             target/wasm32-wasip2/release/test.wasm
```

### Example Test Component

See `examples/wasi-webgpu-test/` for a simple test that:
1. Loads an ONNX model
2. Creates a WASI WebGPU execution provider
3. Runs inference
4. Validates results

## API Usage

### C++ API

```cpp
#include "core/session/onnxruntime_cxx_api.h"
#include "core/providers/wasi-webgpu/wasi_webgpu_provider_factory.h"

// Create session options
Ort::SessionOptions session_options;

// Configure WASI WebGPU execution provider
WasiWebGpuExecutionProviderConfig config;
session_options.AppendExecutionProvider_WasiWebGpu(config);

// Create session
Ort::Session session(env, model_path, session_options);

// Run inference
session.Run(run_options, input_names, inputs, output_names, outputs);
```

### Rust Component (wit-bindgen)

```rust
use wasi::webgpu::webgpu::*;

// Get GPU instance
let gpu = get_gpu();

// Request adapter
let adapter = gpu.request_adapter(None).unwrap();

// Request device
let device = adapter.request_device(None).unwrap();

// Create buffers and run compute shaders
// ... (see wasi:webgpu spec for full API)
```

## Implementation Status

### Completed
- [x] WIT interface integration
- [x] Rust bindings with wit-bindgen
- [x] C FFI wrapper
- [x] Execution provider skeleton
- [x] CMake build configuration
- [x] Basic buffer and shader management

### In Progress
- [ ] Kernel implementations (Conv, MatMul, etc.)
- [ ] Memory management optimization
- [ ] Buffer mapping and data transfer
- [ ] Pipeline caching

### Planned
- [ ] Full operator coverage
- [ ] Performance optimization
- [ ] Graph capture support
- [ ] Profiling integration

## Resources

- **wasi-gfx specification**: https://github.com/WebAssembly/wasi-gfx
- **wasi-gfx-runtime**: https://github.com/wasi-gfx/wasi-gfx-runtime
- **WebGPU specification**: https://www.w3.org/TR/webgpu/
- **WASI Preview 2**: https://github.com/WebAssembly/WASI/tree/main/preview2
- **Component Model**: https://github.com/WebAssembly/component-model

## License

Copyright (c) Microsoft Corporation. All rights reserved.
Licensed under the MIT License.
