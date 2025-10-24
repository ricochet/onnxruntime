// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

#include "wasi_webgpu_execution_provider.h"
#include "core/framework/compute_capability.h"
#include "core/framework/kernel_registry.h"
#include "core/graph/graph_viewer.h"
#include "wasi-webgpu/include/wasi_webgpu.h"

namespace onnxruntime {

WasiWebGpuExecutionProvider::WasiWebGpuExecutionProvider(
    WasiWebGpuExecutionProviderConfig&& config)
    : IExecutionProvider{onnxruntime::kWasiWebGpuExecutionProvider, true} {
  initialized_ = Initialize();
}

WasiWebGpuExecutionProvider::~WasiWebGpuExecutionProvider() {
  Cleanup();
}

bool WasiWebGpuExecutionProvider::Initialize() {
  // Get GPU instance
  gpu_ = wasi_webgpu_get_gpu();
  if (!gpu_) {
    return false;
  }

  // Request adapter
  adapter_ = wasi_webgpu_request_adapter(gpu_);
  if (!adapter_) {
    Cleanup();
    return false;
  }

  // Request device
  device_ = wasi_webgpu_request_device(adapter_);
  if (!device_) {
    Cleanup();
    return false;
  }

  // Get queue
  queue_ = wasi_webgpu_device_get_queue(device_);
  if (!queue_) {
    Cleanup();
    return false;
  }

  return true;
}

void WasiWebGpuExecutionProvider::Cleanup() {
  if (device_) {
    wasi_webgpu_device_destroy(device_);
    device_ = nullptr;
  }
  if (adapter_) {
    wasi_webgpu_adapter_destroy(adapter_);
    adapter_ = nullptr;
  }
  if (gpu_) {
    wasi_webgpu_gpu_destroy(gpu_);
    gpu_ = nullptr;
  }
  queue_ = nullptr;  // Queue is owned by device
}

std::vector<std::unique_ptr<ComputeCapability>>
WasiWebGpuExecutionProvider::GetCapability(
    const onnxruntime::GraphViewer& graph_viewer,
    const IKernelLookup& /*kernel_lookup*/,
    const GraphOptimizerRegistry& /*graph_optimizer_registry*/,
    IResourceAccountant* /*resource_accountant*/) const {
  std::vector<std::unique_ptr<ComputeCapability>> result;

  if (!initialized_) {
    return result;
  }

  // For now, we'll implement a simple strategy:
  // Claim compute-intensive operators that can benefit from GPU acceleration
  // This is a starting point - more sophisticated analysis will be added

  for (auto& node : graph_viewer.Nodes()) {
    const auto& op_type = node.OpType();

    // Check if this is a compute-intensive operator
    bool can_run_on_wasi_webgpu = false;

    // Common compute operators
    if (op_type == "Conv" || op_type == "Gemm" || op_type == "MatMul" ||
        op_type == "Add" || op_type == "Mul" || op_type == "Relu" ||
        op_type == "Sigmoid" || op_type == "Softmax" || op_type == "BatchNormalization") {
      can_run_on_wasi_webgpu = true;
    }

    if (can_run_on_wasi_webgpu) {
      std::unique_ptr<IndexedSubGraph> sub_graph = std::make_unique<IndexedSubGraph>();
      sub_graph->nodes.push_back(node.Index());

      auto capability = std::make_unique<ComputeCapability>(std::move(sub_graph));
      result.push_back(std::move(capability));
    }
  }

  return result;
}

std::shared_ptr<KernelRegistry> WasiWebGpuExecutionProvider::GetKernelRegistry() const {
  // Create and register kernels for WASI WebGPU
  // This will be populated with actual kernel implementations
  static std::shared_ptr<KernelRegistry> registry = std::make_shared<KernelRegistry>();
  return registry;
}

Status WasiWebGpuExecutionProvider::OnRunStart(const onnxruntime::RunOptions& /*run_options*/) {
  if (!initialized_) {
    return Status(common::ONNXRUNTIME, common::FAIL,
                  "WASI WebGPU execution provider not initialized");
  }
  return Status::OK();
}

Status WasiWebGpuExecutionProvider::OnRunEnd(bool /*sync_stream*/,
                                              const onnxruntime::RunOptions& /*run_options*/) {
  return Status::OK();
}

}  // namespace onnxruntime
