use super::*;

/// device side asynchronous create group operation
#[mlir::op(
    "nvgpu.device_async_create_group",
    format = "$inputTokens attr-dict",
    traits(AnyTypeOf<NVGPU_DeviceAsyncToken>(input_tokens), AnyTypeOf<NVGPU_DeviceAsyncToken>(async_token))
)]
pub struct DeviceAsyncCreateGroupOp {
    #[name = "inputTokens"]
    pub input_tokens: Vec<ValueId>,
    #[name = "asyncToken"]
    #[dtype(is = "!nvgpu.device.async.token")]
    pub async_token: Type<'static>,
}
