// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

#pragma once

#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

// Opaque handle types matching Rust bindings
typedef struct WasiGpu WasiGpu;
typedef struct WasiGpuAdapter WasiGpuAdapter;
typedef struct WasiGpuDevice WasiGpuDevice;
typedef struct WasiGpuBuffer WasiGpuBuffer;
typedef struct WasiGpuTexture WasiGpuTexture;
typedef struct WasiGpuCommandEncoder WasiGpuCommandEncoder;
typedef struct WasiGpuComputePassEncoder WasiGpuComputePassEncoder;
typedef struct WasiGpuComputePipeline WasiGpuComputePipeline;
typedef struct WasiGpuBindGroup WasiGpuBindGroup;
typedef struct WasiGpuBindGroupLayout WasiGpuBindGroupLayout;
typedef struct WasiGpuPipelineLayout WasiGpuPipelineLayout;
typedef struct WasiGpuShaderModule WasiGpuShaderModule;
typedef struct WasiGpuQueue WasiGpuQueue;
typedef struct WasiGpuCommandBuffer WasiGpuCommandBuffer;

// Buffer usage flags (matching WebGPU spec)
#define WASI_GPU_BUFFER_USAGE_MAP_READ 0x0001
#define WASI_GPU_BUFFER_USAGE_MAP_WRITE 0x0002
#define WASI_GPU_BUFFER_USAGE_COPY_SRC 0x0004
#define WASI_GPU_BUFFER_USAGE_COPY_DST 0x0008
#define WASI_GPU_BUFFER_USAGE_INDEX 0x0010
#define WASI_GPU_BUFFER_USAGE_VERTEX 0x0020
#define WASI_GPU_BUFFER_USAGE_UNIFORM 0x0040
#define WASI_GPU_BUFFER_USAGE_STORAGE 0x0080
#define WASI_GPU_BUFFER_USAGE_INDIRECT 0x0100
#define WASI_GPU_BUFFER_USAGE_QUERY_RESOLVE 0x0200

// Descriptors
typedef struct WasiGpuBufferDescriptor {
    uint64_t size;
    uint32_t usage;
    bool mapped_at_creation;
} WasiGpuBufferDescriptor;

typedef struct WasiGpuShaderModuleDescriptor {
    const uint8_t* code;
    size_t code_len;
} WasiGpuShaderModuleDescriptor;

typedef struct WasiGpuComputePipelineDescriptor {
    const WasiGpuShaderModule* shader_module;
    const uint8_t* entry_point;
    size_t entry_point_len;
} WasiGpuComputePipelineDescriptor;

// Core API functions
WasiGpu* wasi_webgpu_get_gpu(void);
WasiGpuAdapter* wasi_webgpu_request_adapter(const WasiGpu* gpu);
WasiGpuDevice* wasi_webgpu_request_device(const WasiGpuAdapter* adapter);
WasiGpuQueue* wasi_webgpu_device_get_queue(const WasiGpuDevice* device);

// Device functions
WasiGpuBuffer* wasi_webgpu_device_create_buffer(
    const WasiGpuDevice* device,
    const WasiGpuBufferDescriptor* descriptor);

WasiGpuShaderModule* wasi_webgpu_device_create_shader_module(
    const WasiGpuDevice* device,
    const WasiGpuShaderModuleDescriptor* descriptor);

WasiGpuCommandEncoder* wasi_webgpu_device_create_command_encoder(
    const WasiGpuDevice* device);

// Command encoding
WasiGpuComputePassEncoder* wasi_webgpu_encoder_begin_compute_pass(
    const WasiGpuCommandEncoder* encoder);

void wasi_webgpu_compute_pass_dispatch_workgroups(
    const WasiGpuComputePassEncoder* pass,
    uint32_t x, uint32_t y, uint32_t z);

void wasi_webgpu_compute_pass_end(
    const WasiGpuComputePassEncoder* pass);

WasiGpuCommandBuffer* wasi_webgpu_encoder_finish(
    const WasiGpuCommandEncoder* encoder);

// Queue operations
void wasi_webgpu_queue_submit(
    const WasiGpuQueue* queue,
    const WasiGpuCommandBuffer** command_buffers,
    size_t count);

// Cleanup functions
void wasi_webgpu_gpu_destroy(WasiGpu* gpu);
void wasi_webgpu_adapter_destroy(WasiGpuAdapter* adapter);
void wasi_webgpu_device_destroy(WasiGpuDevice* device);
void wasi_webgpu_buffer_destroy(WasiGpuBuffer* buffer);

#ifdef __cplusplus
}
#endif
