#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.device_async_wait`: Wait for async gpu ops to complete.
///
/// The `nvgpu.device_async_wait` op will block the execution thread until the group
/// associated with the source token is fully completed.
///
/// The optional `$numGroups` attribute gives an upper bound of the number of
/// groups uncompleted when the wait can unblock the thread. For example,  if
/// 16 async groups are pushe and `$numGroups` is set to 12, then the thread
/// will unblock when 12 groups or fewer are in flight (4 groups have
/// completed).
///
/// Example:
///
/// ```mlir
/// nvgpu.device_async_wait %0
/// ```
#[mlir::op("nvgpu.device_async_wait", format = "$asyncDependencies attr-dict", ods("numGroups" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct DeviceAsyncWaitOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: ValueId,
    #[attr(name = "numGroups", int = "i32")]
    pub num_groups: Option<Attribute<'a>>,
    #[dtype(is = "!nvgpu.device.async.token")]
    pub async_dependencies_ty: Type<'a>,
}
