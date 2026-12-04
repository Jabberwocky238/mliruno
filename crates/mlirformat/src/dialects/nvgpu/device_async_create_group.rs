#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.device_async_create_group`: device side asynchronous create group operation
///
/// The `nvgpu.device_async_create_group` op creates a group of memory accesses
///   containing all the pending `device_async_copy` operations associated with
///   argument tokens. Each token can only be part of one group.
///
///   It returns a token that can be use to wait until the group fully completes.
///
///   This is meant to be used with `nvgpu.device_async_wait` to synchronize copies
///   as explained in those ops descriptions.
///
///   Groups are executed in the order they are created.
///
///   Example:
///
/// ```mlir
///   %0 = nvgpu.device_async_create_group
/// ```
#[mlir::op("nvgpu.device_async_create_group", format = "$inputTokens attr-dict", results(async_token))]
pub struct DeviceAsyncCreateGroupOp<'a> {
    #[slot(input_tokens_ty, name = "inputTokens")]
    pub input_tokens: Vec<ValueId>,
    #[dtype(is = "!nvgpu.device.async.token")]
    pub input_tokens_ty: Type<'a>,
    #[dtype(is = "!nvgpu.device.async.token")]
    pub async_token: Type<'a>,
}
