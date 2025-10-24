// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

#pragma once

#include "core/framework/execution_provider.h"
#include "core/framework/session_options.h"

// Forward declarations for WASI WebGPU types
struct WasiGpuDevice;
struct WasiGpuQueue;
struct WasiGpu;
struct WasiGpuAdapter;

namespace onnxruntime {

struct WasiWebGpuExecutionProviderConfig {
  WasiWebGpuExecutionProviderConfig() = default;
  WasiWebGpuExecutionProviderConfig(WasiWebGpuExecutionProviderConfig&&) = default;
  WasiWebGpuExecutionProviderConfig& operator=(WasiWebGpuExecutionProviderConfig&&) = default;
  ORT_DISALLOW_COPY_AND_ASSIGNMENT(WasiWebGpuExecutionProviderConfig);
};

class WasiWebGpuExecutionProvider : public IExecutionProvider {
 public:
  explicit WasiWebGpuExecutionProvider(WasiWebGpuExecutionProviderConfig&& config);
  ~WasiWebGpuExecutionProvider() override;

  std::vector<std::unique_ptr<ComputeCapability>> GetCapability(
      const onnxruntime::GraphViewer& graph_viewer,
      const IKernelLookup& kernel_lookup,
      const GraphOptimizerRegistry& graph_optimizer_registry,
      IResourceAccountant* resource_accountant) const override;

  std::shared_ptr<KernelRegistry> GetKernelRegistry() const override;

  DataLayout GetPreferredLayout() const override {
    return DataLayout::NCHW;
  }

  FusionStyle GetFusionStyle() const override {
    return FusionStyle::FilteredGraphViewer;
  }

  bool ConcurrentRunSupported() const override {
    return false;
  }

  Status OnRunStart(const onnxruntime::RunOptions& run_options) override;
  Status OnRunEnd(bool sync_stream, const onnxruntime::RunOptions& run_options) override;

  WasiGpuDevice* GetDevice() const { return device_; }
  WasiGpuQueue* GetQueue() const { return queue_; }

 private:
  bool Initialize();
  void Cleanup();

  WasiGpu* gpu_ = nullptr;
  WasiGpuAdapter* adapter_ = nullptr;
  WasiGpuDevice* device_ = nullptr;
  WasiGpuQueue* queue_ = nullptr;
  bool initialized_ = false;
};

}  // namespace onnxruntime
