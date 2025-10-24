# WASI WebGPU Execution Provider

The WASI WebGPU Execution Provider enables GPU-accelerated inference in ONNX Runtime when running as a WebAssembly component using WASI Preview 2 (Component Model). This provider leverages the `wasi:webgpu` interface from the [wasi-gfx proposal](https://github.com/WebAssembly/wasi-gfx) to access GPU compute capabilities.

## Overview

### Key Features

- **WebGPU API Access**: Full access to WebGPU compute capabilities through WASI
- **Component Model**: Built on WASI Preview 2 Component Model for standardized interfaces
- **Cross-Platform**: Works with any runtime supporting wasi:webgpu (wasmtime, etc.)
- **GPU Acceleration**: Leverages GPU for compute-intensive ML operations
- **Portable**: Same WASM binary can run on different platforms with wasi-gfx-runtime

### Architecture

```
┌──────────────────────────────────────────┐
│        ONNX Runtime Application          │
└──────────────┬───────────────────────────┘
               │
┌──────────────▼───────────────────────────┐
│   WasiWebGpu Execution Provider (C++)    │
└──────────────┬───────────────────────────┘
               │ C FFI
┌──────────────▼───────────────────────────┐
│   Rust WASI WebGPU Bindings (wit-bindgen)│
└──────────────┬───────────────────────────┘
               │ Component Model
┌──────────────▼───────────────────────────┐
│          wasi:webgpu Interface           │
└──────────────┬───────────────────────────┘
               │
┌──────────────▼───────────────────────────┐
│   wasi-gfx-runtime + wasmtime            │
└──────────────────────────────────────────┘
```

## Requirements

### Build Requirements

1. **Rust Toolchain** (1.75+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup target add wasm32-wasip2
   ```

2. **WASI SDK**
   ```bash
   # Download from https://github.com/WebAssembly/wasi-sdk/releases
   wget https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-21/wasi-sdk-21.0-linux.tar.gz
   tar xzf wasi-sdk-21.0-linux.tar.gz
   export WASI_SDK_PATH=$(pwd)/wasi-sdk-21.0
   ```

3. **cargo-component**
   ```bash
   cargo install cargo-component
   ```

### Runtime Requirements

1. **wasmtime** (with component model support)
   ```bash
   cargo install wasmtime-cli
   ```

2. **wasi-gfx-runtime**
   ```bash
   git clone https://github.com/wasi-gfx/wasi-gfx-runtime
   cd wasi-gfx-runtime
   cargo build --release
   ```

3. **GPU with WebGPU Support**
   - Vulkan, Metal, or DirectX 12 compatible GPU
   - Up-to-date graphics drivers

## Building ONNX Runtime with WASI WebGPU

### Build Script

```bash
cd onnxruntime

# Configure and build
./build.sh \
  --config Release \
  --build_wasm \
  --use_wasi_webgpu \
  --skip_tests \
  --parallel \
  --cmake_extra_defines \
    CMAKE_TOOLCHAIN_FILE=$WASI_SDK_PATH/share/cmake/wasi-sdk.cmake \
    CMAKE_SYSTEM_NAME=WASI \
    CMAKE_SYSTEM_PROCESSOR=wasm32
```

### Manual CMake Configuration

```bash
cmake -S . -B build \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_TOOLCHAIN_FILE=$WASI_SDK_PATH/share/cmake/wasi-sdk.cmake \
  -DCMAKE_SYSTEM_NAME=WASI \
  -DCMAKE_SYSTEM_PROCESSOR=wasm32 \
  -Donnxruntime_USE_WASI_WEBGPU=ON \
  -Donnxruntime_BUILD_UNIT_TESTS=OFF

cmake --build build --config Release
```

## Usage

### C++ API

```cpp
#include <onnxruntime/core/session/onnxruntime_cxx_api.h>
#include <onnxruntime/core/providers/wasi-webgpu/wasi_webgpu_provider_factory.h>

int main() {
    // Initialize ONNX Runtime environment
    Ort::Env env(ORT_LOGGING_LEVEL_WARNING, "wasi_webgpu_example");

    // Create session options
    Ort::SessionOptions session_options;

    // Configure WASI WebGPU execution provider
    WasiWebGpuExecutionProviderConfig config;
    auto factory = CreateExecutionProviderFactory_WasiWebGpu(config);
    session_options.AppendExecutionProvider(std::move(factory));

    // Load model
    const char* model_path = "model.onnx";
    Ort::Session session(env, model_path, session_options);

    // Prepare input
    std::vector<float> input_data(/* ... */);
    std::vector<int64_t> input_shape{1, 3, 224, 224};

    auto memory_info = Ort::MemoryInfo::CreateCpu(
        OrtArenaAllocator, OrtMemTypeDefault);
    Ort::Value input_tensor = Ort::Value::CreateTensor<float>(
        memory_info, input_data.data(), input_data.size(),
        input_shape.data(), input_shape.size());

    // Run inference
    const char* input_names[] = {"input"};
    const char* output_names[] = {"output"};
    auto output_tensors = session.Run(
        Ort::RunOptions{nullptr},
        input_names, &input_tensor, 1,
        output_names, 1);

    // Process output
    float* output_data = output_tensors[0].GetTensorMutableData<float>();
    // ...

    return 0;
}
```

### Python API (Future)

```python
import onnxruntime as ort

# Configure session with WASI WebGPU
session_options = ort.SessionOptions()
session_options.register_execution_provider('WasiWebGpuExecutionProvider')

# Create session
session = ort.InferenceSession('model.onnx', session_options)

# Run inference
outputs = session.run(['output'], {'input': input_data})
```

## Running with wasmtime

### Basic Execution

```bash
wasmtime run \
  --wasm component-model \
  --wasi preview2 \
  --dir . \
  onnxruntime_app.wasm \
  -- model.onnx input.bin
```

### With wasi-gfx-runtime

```bash
# Ensure wasi-gfx-runtime is in your PATH or LD_LIBRARY_PATH
export LD_LIBRARY_PATH=/path/to/wasi-gfx-runtime/target/release:$LD_LIBRARY_PATH

wasmtime run \
  --wasm component-model \
  --wasi preview2 \
  --dir . \
  onnxruntime_app.wasm
```

## Supported Operators

The WASI WebGPU EP currently supports the following operators:

### Compute Operators
- ✅ Conv (2D convolution)
- ✅ Gemm (General matrix multiply)
- ✅ MatMul
- ✅ Add
- ✅ Mul
- ✅ Relu
- ✅ Sigmoid
- ✅ Softmax
- ✅ BatchNormalization

### In Progress
- ⏳ ConvTranspose
- ⏳ MaxPool
- ⏳ AveragePool
- ⏳ Concat
- ⏳ Reshape

### Planned
- 📋 LSTM
- 📋 GRU
- 📋 Attention mechanisms

## Performance Considerations

### Best Practices

1. **Batch Operations**: Group operations to minimize host-device transfers
2. **Buffer Reuse**: Enable buffer caching for repeated inferences
3. **Model Optimization**: Use ONNX Runtime's graph optimizations
4. **Memory Management**: Pre-allocate buffers when possible

### Benchmarking

```bash
# Build with benchmarking enabled
./build.sh --config Release --build_wasm --use_wasi_webgpu --enable_profiling

# Run with profiling
wasmtime run --profile onnxruntime_app.wasm
```

## Troubleshooting

### Common Issues

#### 1. "wasm32-wasip2 target not found"

```bash
rustup target add wasm32-wasip2
```

#### 2. "Failed to request adapter"

Ensure:
- GPU drivers are up to date
- wasi-gfx-runtime is properly installed
- Wasmtime has access to GPU resources

#### 3. "Compilation failed: undefined symbol"

Check that:
- WASI SDK version matches requirements
- All Rust dependencies are built for wasm32-wasip2
- C FFI symbols are properly exported

#### 4. "Component model not supported"

Update wasmtime:
```bash
cargo install wasmtime-cli --force
```

### Debug Mode

Enable verbose logging:

```cpp
Ort::Env env(ORT_LOGGING_LEVEL_VERBOSE, "debug");
```

Or set environment variable:
```bash
export ORT_LOG_SEVERITY_LEVEL=1
```

## Limitations

### Current Limitations

1. **Synchronous Execution Only**: Concurrent execution not supported
2. **Memory Constraints**: Limited by WebGPU buffer size limits
3. **Operator Coverage**: Not all ONNX operators implemented yet
4. **Platform Support**: Requires wasi-gfx-runtime compatible platform

### WebGPU API Limitations

- Maximum buffer size: typically 2GB (driver dependent)
- Maximum texture dimensions: 16384x16384 (typical)
- Maximum bind groups: 4
- No direct CPU/GPU memory sharing in WASI context

## Future Work

- [ ] Expand operator coverage
- [ ] Optimize memory allocation strategies
- [ ] Add graph capture support
- [ ] Implement async execution
- [ ] Add Python bindings
- [ ] Performance optimization passes
- [ ] Integration with ONNX Runtime's quantization tools

## Resources

### Documentation
- [wasi-gfx Specification](https://github.com/WebAssembly/wasi-gfx)
- [WebGPU Specification](https://www.w3.org/TR/webgpu/)
- [WASI Preview 2](https://github.com/WebAssembly/WASI/tree/main/preview2)
- [Component Model](https://github.com/WebAssembly/component-model)

### Repositories
- [wasi-gfx-runtime](https://github.com/wasi-gfx/wasi-gfx-runtime)
- [wasmtime](https://github.com/bytecodealliance/wasmtime)
- [wit-bindgen](https://github.com/bytecodealliance/wit-bindgen)

### Community
- WASI graphics subgroup meetings (Tuesdays 17:00-18:00 UTC)
- [WASI Discord](https://discord.gg/wasm)

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](../../CONTRIBUTING.md) for guidelines.

## License

Copyright (c) Microsoft Corporation. All rights reserved.
Licensed under the MIT License. See [LICENSE](../../LICENSE) for details.
