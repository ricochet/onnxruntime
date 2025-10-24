// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

#pragma once

#include <memory>
#include "core/providers/providers.h"

namespace onnxruntime {

struct WasiWebGpuExecutionProviderConfig;

std::shared_ptr<IExecutionProviderFactory> CreateExecutionProviderFactory_WasiWebGpu(
    const WasiWebGpuExecutionProviderConfig& config);

}  // namespace onnxruntime
