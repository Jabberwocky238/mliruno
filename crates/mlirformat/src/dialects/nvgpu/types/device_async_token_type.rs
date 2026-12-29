use crate::mlir;

/// 设备侧异步拷贝的令牌
#[mlir::ty(
    "nvgpu.device.async.token",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceAsyncTokenType;
