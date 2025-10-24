// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

//! Example test for ONNX Runtime with WASI WebGPU
//!
//! This demonstrates basic GPU compute using wasi:webgpu

wit_bindgen::generate!({
    world: "test-app",
    path: "wit",
});

use wasi::webgpu::webgpu::*;

/// Simple test that initializes WebGPU and creates a buffer
#[no_mangle]
pub extern "C" fn test_basic_webgpu_init() -> i32 {
    // Get GPU instance
    let gpu = get_gpu();

    // Request adapter
    let adapter = match gpu.request_adapter(None) {
        Some(a) => a,
        None => return -1,
    };

    // Get adapter info
    let info = adapter.info();
    println!("WebGPU Adapter Info:");
    println!("  Vendor: {}", info.vendor());
    println!("  Device: {}", info.device());
    println!("  Description: {}", info.description());

    // Request device
    let device = match adapter.request_device(None) {
        Ok(d) => d,
        Err(_) => return -2,
    };

    println!("Device created successfully!");

    // Create a simple buffer
    let buffer_desc = GpuBufferDescriptor {
        size: 1024,
        usage: 0x0080, // STORAGE usage
        mapped_at_creation: Some(false),
        label: Some("test_buffer".to_string()),
    };

    let buffer = device.create_buffer(buffer_desc);
    println!("Buffer created successfully!");

    // Get the queue
    let _queue = device.queue();
    println!("Queue obtained successfully!");

    // Cleanup
    buffer.destroy();
    device.destroy();

    0 // Success
}

/// Test that creates a simple compute shader
#[no_mangle]
pub extern "C" fn test_compute_shader() -> i32 {
    // Get GPU instance
    let gpu = get_gpu();
    let adapter = match gpu.request_adapter(None) {
        Some(a) => a,
        None => return -1,
    };

    let device = match adapter.request_device(None) {
        Ok(d) => d,
        Err(_) => return -2,
    };

    // Simple compute shader that doubles values
    let shader_code = r#"
        @group(0) @binding(0) var<storage, read> input: array<f32>;
        @group(0) @binding(1) var<storage, read_write> output: array<f32>;

        @compute @workgroup_size(64)
        fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
            let index = global_id.x;
            if (index < arrayLength(&input)) {
                output[index] = input[index] * 2.0;
            }
        }
    "#;

    let shader_desc = GpuShaderModuleDescriptor {
        code: shader_code.to_string(),
        compilation_hints: None,
        label: Some("double_shader".to_string()),
    };

    let shader = device.create_shader_module(shader_desc);
    println!("Compute shader created successfully!");

    // Get compilation info
    let comp_info = shader.get_compilation_info();
    let messages = comp_info.messages();

    if !messages.is_empty() {
        println!("Shader compilation messages:");
        for msg in messages {
            println!("  [{:?}] {}", msg.message_type(), msg.message());
        }
    } else {
        println!("No compilation messages - shader is valid!");
    }

    // Cleanup
    device.destroy();

    0 // Success
}

/// Main entry point for the component
#[no_mangle]
pub extern "C" fn run_tests() -> i32 {
    println!("=== WASI WebGPU Test Suite ===\n");

    println!("Test 1: Basic WebGPU Initialization");
    let result1 = test_basic_webgpu_init();
    if result1 != 0 {
        println!("FAILED with code {}\n", result1);
        return result1;
    }
    println!("PASSED\n");

    println!("Test 2: Compute Shader Creation");
    let result2 = test_compute_shader();
    if result2 != 0 {
        println!("FAILED with code {}\n", result2);
        return result2;
    }
    println!("PASSED\n");

    println!("=== All Tests Passed ===");
    0
}
