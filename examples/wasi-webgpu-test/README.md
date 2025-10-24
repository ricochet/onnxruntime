# WASI WebGPU Test Example

## Current Status

**Note**: This example is currently a **stub/template** because:

1. **wasi-gfx is in active development** (Phase 2) and the WIT interface is evolving
2. **wasi-gfx-runtime** integration with wasmtime is still being finalized
3. **WIT dependency resolution** for cargo-component needs the wasi-gfx package properly published

## What's Provided

This directory contains:
- ✅ Example code structure showing how to use wasi:webgpu API
- ✅ Build configuration template
- ✅ Documentation of the intended usage
- ⏳ Full build integration (pending wasi-gfx stabilization)

## Prerequisites (Future)

Once wasi-gfx is ready, you'll need:

1. **Rust with wasm32-wasip2 target**:
   ```bash
   rustup target add wasm32-wasip2
   ```

2. **cargo-component**:
   ```bash
   cargo install cargo-component
   ```

3. **wasmtime** (with component model and wasi-gfx support):
   ```bash
   cargo install wasmtime-cli
   ```

4. **wasi-gfx-runtime**:
   ```bash
   git clone https://github.com/wasi-gfx/wasi-gfx-runtime
   cd wasi-gfx-runtime
   cargo build --release
   ```

## Building (When Ready)

```bash
# Install wasi-gfx WIT files
wasm-tools component wit install wasi:webgpu@0.0.1

# Build the component
cargo component build --release
```

## Running (When Ready)

```bash
wasmtime run --wasm component-model \
             --wasi preview2 \
             target/wasm32-wasip2/release/wasi_webgpu_test.wasm
```

## Expected Output

```
=== WASI WebGPU Test Suite ===

Test 1: Basic WebGPU Initialization
WebGPU Adapter Info:
  Vendor: <vendor name>
  Device: <device name>
  Description: <description>
Device created successfully!
Buffer created successfully!
Queue obtained successfully!
PASSED

Test 2: Compute Shader Creation
Compute shader created successfully!
No compilation messages - shader is valid!
PASSED

=== All Tests Passed ===
```

## Alternative: Testing the C API

While the full WASM component build is pending, you can test the underlying implementation using the C API and Rust bindings directly:

```bash
cd ../../onnxruntime/wasi-webgpu
cargo test --target wasm32-wasip2
```

## Implementation Reference

The example code (`src/lib.rs`) shows how the wasi:webgpu API will be used:

```rust
// Get GPU instance
let gpu = get_gpu();

// Request adapter
let adapter = gpu.request_adapter(None).unwrap();

// Request device
let device = adapter.request_device(None).unwrap();

// Create buffer
let buffer_desc = GpuBufferDescriptor {
    size: 1024,
    usage: 0x0080, // STORAGE
    mapped_at_creation: Some(false),
    label: Some("test_buffer".to_string()),
};
let buffer = device.create_buffer(buffer_desc);
```

## Current Workaround

For now, you can:

1. **Use the existing WebGPU EP** for browser-based WASM (via Emscripten)
2. **Wait for wasi-gfx Phase 2 completion** for native WASM with GPU
3. **Use the C++ WebGPU EP** for native desktop applications

## Timeline

- **Q4 2025**: wasi-gfx Phase 2 expected to reach candidate
- **Q1 2026**: wasi-gfx-runtime integration with wasmtime
- **Q2 2026**: Full ONNX Runtime support with wasi:webgpu

## Resources

- [wasi-gfx Specification](https://github.com/WebAssembly/wasi-gfx)
- [wasi-gfx-runtime](https://github.com/wasi-gfx/wasi-gfx-runtime)
- [Component Model](https://component-model.bytecodealliance.org/)

## Contributing

Once wasi-gfx stabilizes, contributions are welcome to:
- Update WIT dependencies
- Add more test cases
- Optimize performance
- Expand operator coverage

## License

Copyright (c) Microsoft Corporation. All rights reserved.
Licensed under the MIT License.
