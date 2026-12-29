use super::*;

use mlircontext::Attr;

/// Wait for async gpu ops to complete.
#[mlir::op(
    "nvgpu.device_async_wait",
    format = "$asyncDependencies attr-dict",
    traits(AnyTypeOf<NVGPU_DeviceAsyncToken>(async_dependencies))
)]
pub struct DeviceAsyncWaitOp {
    #[name = "asyncDependencies"]
    pub async_dependencies: ValueId,
    #[name = "numGroups"]
    #[attr(int = "i32")]
    pub num_groups: Option<Attr>,
}
