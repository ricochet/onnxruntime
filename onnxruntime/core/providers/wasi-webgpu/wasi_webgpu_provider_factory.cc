// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

#include "wasi_webgpu_provider_factory.h"
#include "wasi_webgpu_execution_provider.h"
#include "core/session/abi_session_options_impl.h"

namespace onnxruntime {

struct WasiWebGpuProviderFactory : IExecutionProviderFactory {
  WasiWebGpuProviderFactory(const WasiWebGpuExecutionProviderConfig& config)
      : config_(config) {}

  std::unique_ptr<IExecutionProvider> CreateProvider() override {
    WasiWebGpuExecutionProviderConfig config_copy;
    // Copy config if needed
    return std::make_unique<WasiWebGpuExecutionProvider>(std::move(config_copy));
  }

 private:
  WasiWebGpuExecutionProviderConfig config_;
};

std::shared_ptr<IExecutionProviderFactory> CreateExecutionProviderFactory_WasiWebGpu(
    const WasiWebGpuExecutionProviderConfig& config) {
  return std::make_shared<WasiWebGpuProviderFactory>(config);
}

}  // namespace onnxruntime
