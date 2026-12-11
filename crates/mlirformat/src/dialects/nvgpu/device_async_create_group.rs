use super::*;

/// device side asynchronous create group operation
#[mlir::op(
    "nvgpu.device_async_create_group",
    format = "$inputTokens attr-dict"
)]
pub struct DeviceAsyncCreateGroupOp {
    #[name = "inputTokens"]
    pub input_tokens: Vec<ValueId>,
    #[name = "asyncToken"]
    pub async_token: Type<'static>,
}
