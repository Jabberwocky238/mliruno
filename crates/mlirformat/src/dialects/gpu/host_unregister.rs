#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.host_unregister`: Unregisters a memref for access from device.
///
/// This op unmaps the provided host buffer from the device address space.
///
/// This operation may not be supported in every environment, there is not yet a
///     way to check at runtime whether this feature is supported.
#[mlir::op("gpu.host_unregister", format = "$value attr-dict `:` type($value)")]
pub struct HostUnregisterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}
