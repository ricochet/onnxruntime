# Copyright (c) Microsoft Corporation. All rights reserved.
# Licensed under the MIT License.

if (NOT CMAKE_SYSTEM_NAME STREQUAL "WASI")
  message(FATAL_ERROR "WASI WebGPU EP can only be used when targeting WASI (wasip2)")
endif()

add_compile_definitions(USE_WASI_WEBGPU=1)

# Source files for the execution provider
file(GLOB_RECURSE onnxruntime_providers_wasi_webgpu_cc_srcs CONFIGURE_DEPENDS
  "${ONNXRUNTIME_ROOT}/core/providers/wasi-webgpu/*.h"
  "${ONNXRUNTIME_ROOT}/core/providers/wasi-webgpu/*.cc"
)

source_group(TREE ${REPO_ROOT} FILES ${onnxruntime_providers_wasi_webgpu_cc_srcs})

# Create the execution provider library
onnxruntime_add_static_library(onnxruntime_providers_wasi_webgpu
  ${onnxruntime_providers_wasi_webgpu_cc_srcs})

target_compile_features(onnxruntime_providers_wasi_webgpu PRIVATE cxx_std_17)

onnxruntime_add_include_to_target(onnxruntime_providers_wasi_webgpu
  onnxruntime_common onnx onnx_proto flatbuffers::flatbuffers safeint_interface)

# Add wasi-webgpu include directory
target_include_directories(onnxruntime_providers_wasi_webgpu PRIVATE
  ${ONNXRUNTIME_ROOT}/wasi-webgpu/include
)

# Build the Rust WASI WebGPU bindings
set(WASI_WEBGPU_DIR "${ONNXRUNTIME_ROOT}/wasi-webgpu")
set(WASI_WEBGPU_TARGET_DIR "${CMAKE_CURRENT_BINARY_DIR}/wasi-webgpu-target")

# Check if cargo is available
find_program(CARGO_EXECUTABLE cargo)
if(NOT CARGO_EXECUTABLE)
  message(FATAL_ERROR "cargo not found. Please install Rust and cargo for WASI WebGPU support")
endif()

# Check if wasm32-wasip2 target is installed
execute_process(
  COMMAND ${CARGO_EXECUTABLE} --version
  OUTPUT_VARIABLE CARGO_VERSION
  OUTPUT_STRIP_TRAILING_WHITESPACE
)
message(STATUS "Found cargo: ${CARGO_VERSION}")

# Build the Rust library
set(WASI_WEBGPU_LIB "${WASI_WEBGPU_TARGET_DIR}/wasm32-wasip2/release/libonnxruntime_wasi_webgpu.a")

add_custom_command(
  OUTPUT ${WASI_WEBGPU_LIB}
  COMMAND ${CARGO_EXECUTABLE} build --release --target wasm32-wasip2
          --target-dir ${WASI_WEBGPU_TARGET_DIR}
  WORKING_DIRECTORY ${WASI_WEBGPU_DIR}
  DEPENDS
    ${WASI_WEBGPU_DIR}/Cargo.toml
    ${WASI_WEBGPU_DIR}/src/lib.rs
    ${WASI_WEBGPU_DIR}/src/c_api.rs
  COMMENT "Building WASI WebGPU Rust bindings"
  VERBATIM
)

add_custom_target(wasi_webgpu_rust_bindings
  DEPENDS ${WASI_WEBGPU_LIB}
)

# Create imported library for the Rust library
add_library(wasi_webgpu_bindings STATIC IMPORTED GLOBAL)
set_target_properties(wasi_webgpu_bindings PROPERTIES
  IMPORTED_LOCATION ${WASI_WEBGPU_LIB}
)
add_dependencies(wasi_webgpu_bindings wasi_webgpu_rust_bindings)

# Link the Rust library
target_link_libraries(onnxruntime_providers_wasi_webgpu PRIVATE wasi_webgpu_bindings)

add_dependencies(onnxruntime_providers_wasi_webgpu wasi_webgpu_rust_bindings)

set_target_properties(onnxruntime_providers_wasi_webgpu PROPERTIES FOLDER "ONNXRuntime")
