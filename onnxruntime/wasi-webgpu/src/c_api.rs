// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

//! C API wrapper for WASI WebGPU bindings
//!
//! This module provides a C-compatible API that can be called from ONNX Runtime C++ code.

use crate::bindings::wasi::webgpu::webgpu;

/// Opaque handle types for C API
#[repr(C)]
pub struct WasiGpu {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuAdapter {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuDevice {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuBuffer {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuTexture {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuCommandEncoder {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuComputePassEncoder {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuComputePipeline {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuBindGroup {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuBindGroupLayout {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuPipelineLayout {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuShaderModule {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuQueue {
    _private: [u8; 0],
}

#[repr(C)]
pub struct WasiGpuCommandBuffer {
    _private: [u8; 0],
}

/// Buffer descriptor for C API
#[repr(C)]
pub struct WasiGpuBufferDescriptor {
    pub size: u64,
    pub usage: u32,
    pub mapped_at_creation: bool,
}

/// Shader module descriptor
#[repr(C)]
pub struct WasiGpuShaderModuleDescriptor {
    pub code: *const u8,
    pub code_len: usize,
}

/// Compute pipeline descriptor
#[repr(C)]
pub struct WasiGpuComputePipelineDescriptor {
    pub shader_module: *const WasiGpuShaderModule,
    pub entry_point: *const u8,
    pub entry_point_len: usize,
}

/// Initialize the WebGPU interface and get GPU instance
#[no_mangle]
pub extern "C" fn wasi_webgpu_get_gpu() -> *mut WasiGpu {
    let gpu = webgpu::get_gpu();
    Box::into_raw(Box::new(gpu)) as *mut WasiGpu
}

/// Request adapter
#[no_mangle]
pub extern "C" fn wasi_webgpu_request_adapter(
    gpu: *const WasiGpu,
) -> *mut WasiGpuAdapter {
    if gpu.is_null() {
        return core::ptr::null_mut();
    }

    let gpu_ref = unsafe { &*(gpu as *const webgpu::Gpu) };
    match gpu_ref.request_adapter(None) {
        Some(adapter) => Box::into_raw(Box::new(adapter)) as *mut WasiGpuAdapter,
        None => core::ptr::null_mut(),
    }
}

/// Request device from adapter
#[no_mangle]
pub extern "C" fn wasi_webgpu_request_device(
    adapter: *const WasiGpuAdapter,
) -> *mut WasiGpuDevice {
    if adapter.is_null() {
        return core::ptr::null_mut();
    }

    let adapter_ref = unsafe { &*(adapter as *const webgpu::GpuAdapter) };
    match adapter_ref.request_device(None) {
        Ok(device) => Box::into_raw(Box::new(device)) as *mut WasiGpuDevice,
        Err(_) => core::ptr::null_mut(),
    }
}

/// Get device queue
#[no_mangle]
pub extern "C" fn wasi_webgpu_device_get_queue(
    device: *const WasiGpuDevice,
) -> *mut WasiGpuQueue {
    if device.is_null() {
        return core::ptr::null_mut();
    }

    let device_ref = unsafe { &*(device as *const webgpu::GpuDevice) };
    let queue = device_ref.queue();
    Box::into_raw(Box::new(queue)) as *mut WasiGpuQueue
}

/// Create buffer
#[no_mangle]
pub extern "C" fn wasi_webgpu_device_create_buffer(
    device: *const WasiGpuDevice,
    descriptor: *const WasiGpuBufferDescriptor,
) -> *mut WasiGpuBuffer {
    if device.is_null() || descriptor.is_null() {
        return core::ptr::null_mut();
    }

    let device_ref = unsafe { &*(device as *const webgpu::GpuDevice) };
    let desc = unsafe { &*descriptor };

    let buffer_desc = webgpu::GpuBufferDescriptor {
        size: desc.size,
        usage: desc.usage,
        mapped_at_creation: Some(desc.mapped_at_creation),
        label: None,
    };

    let buffer = device_ref.create_buffer(buffer_desc);
    Box::into_raw(Box::new(buffer)) as *mut WasiGpuBuffer
}

/// Create shader module
#[no_mangle]
pub extern "C" fn wasi_webgpu_device_create_shader_module(
    device: *const WasiGpuDevice,
    descriptor: *const WasiGpuShaderModuleDescriptor,
) -> *mut WasiGpuShaderModule {
    if device.is_null() || descriptor.is_null() {
        return core::ptr::null_mut();
    }

    let device_ref = unsafe { &*(device as *const webgpu::GpuDevice) };
    let desc = unsafe { &*descriptor };

    let code_slice = unsafe {
        core::slice::from_raw_parts(desc.code, desc.code_len)
    };

    // Convert to UTF-8 string
    let code = match core::str::from_utf8(code_slice) {
        Ok(s) => s.to_string(),
        Err(_) => return core::ptr::null_mut(),
    };

    let shader_desc = webgpu::GpuShaderModuleDescriptor {
        code,
        compilation_hints: None,
        label: None,
    };

    let shader = device_ref.create_shader_module(shader_desc);
    Box::into_raw(Box::new(shader)) as *mut WasiGpuShaderModule
}

/// Create command encoder
#[no_mangle]
pub extern "C" fn wasi_webgpu_device_create_command_encoder(
    device: *const WasiGpuDevice,
) -> *mut WasiGpuCommandEncoder {
    if device.is_null() {
        return core::ptr::null_mut();
    }

    let device_ref = unsafe { &*(device as *const webgpu::GpuDevice) };
    let encoder = device_ref.create_command_encoder(None);
    Box::into_raw(Box::new(encoder)) as *mut WasiGpuCommandEncoder
}

/// Begin compute pass
#[no_mangle]
pub extern "C" fn wasi_webgpu_encoder_begin_compute_pass(
    encoder: *const WasiGpuCommandEncoder,
) -> *mut WasiGpuComputePassEncoder {
    if encoder.is_null() {
        return core::ptr::null_mut();
    }

    let encoder_ref = unsafe { &*(encoder as *const webgpu::GpuCommandEncoder) };
    let compute_pass = encoder_ref.begin_compute_pass(None);
    Box::into_raw(Box::new(compute_pass)) as *mut WasiGpuComputePassEncoder
}

/// Dispatch workgroups
#[no_mangle]
pub extern "C" fn wasi_webgpu_compute_pass_dispatch_workgroups(
    pass: *const WasiGpuComputePassEncoder,
    x: u32,
    y: u32,
    z: u32,
) {
    if pass.is_null() {
        return;
    }

    let pass_ref = unsafe { &*(pass as *const webgpu::GpuComputePassEncoder) };
    pass_ref.dispatch_workgroups(x, Some(y), Some(z));
}

/// End compute pass
#[no_mangle]
pub extern "C" fn wasi_webgpu_compute_pass_end(
    pass: *const WasiGpuComputePassEncoder,
) {
    if pass.is_null() {
        return;
    }

    let pass_ref = unsafe { &*(pass as *const webgpu::GpuComputePassEncoder) };
    pass_ref.end();
}

/// Finish command encoder
#[no_mangle]
pub extern "C" fn wasi_webgpu_encoder_finish(
    encoder: *const WasiGpuCommandEncoder,
) -> *mut WasiGpuCommandBuffer {
    if encoder.is_null() {
        return core::ptr::null_mut();
    }

    let encoder_ref = unsafe { &*(encoder as *const webgpu::GpuCommandEncoder) };
    let command_buffer = encoder_ref.finish(None);
    Box::into_raw(Box::new(command_buffer)) as *mut WasiGpuCommandBuffer
}

/// Submit command buffers
#[no_mangle]
pub extern "C" fn wasi_webgpu_queue_submit(
    queue: *const WasiGpuQueue,
    command_buffers: *const *const WasiGpuCommandBuffer,
    count: usize,
) {
    if queue.is_null() || command_buffers.is_null() {
        return;
    }

    let queue_ref = unsafe { &*(queue as *const webgpu::GpuQueue) };
    let cmd_buffers_slice = unsafe {
        core::slice::from_raw_parts(
            command_buffers as *const &webgpu::GpuCommandBuffer,
            count
        )
    };

    queue_ref.submit(cmd_buffers_slice.to_vec());
}

/// Cleanup functions
#[no_mangle]
pub extern "C" fn wasi_webgpu_gpu_destroy(gpu: *mut WasiGpu) {
    if !gpu.is_null() {
        unsafe {
            let _ = Box::from_raw(gpu as *mut webgpu::Gpu);
        }
    }
}

#[no_mangle]
pub extern "C" fn wasi_webgpu_adapter_destroy(adapter: *mut WasiGpuAdapter) {
    if !adapter.is_null() {
        unsafe {
            let _ = Box::from_raw(adapter as *mut webgpu::GpuAdapter);
        }
    }
}

#[no_mangle]
pub extern "C" fn wasi_webgpu_device_destroy(device: *mut WasiGpuDevice) {
    if !device.is_null() {
        unsafe {
            let device_ref = &*(device as *const webgpu::GpuDevice);
            device_ref.destroy();
            let _ = Box::from_raw(device as *mut webgpu::GpuDevice);
        }
    }
}

#[no_mangle]
pub extern "C" fn wasi_webgpu_buffer_destroy(buffer: *mut WasiGpuBuffer) {
    if !buffer.is_null() {
        unsafe {
            let buffer_ref = &*(buffer as *const webgpu::GpuBuffer);
            buffer_ref.destroy();
            let _ = Box::from_raw(buffer as *mut webgpu::GpuBuffer);
        }
    }
}
